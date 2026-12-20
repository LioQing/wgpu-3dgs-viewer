#![doc = include_str!("../README.md")]

mod buffer;
mod camera;
mod depth_sorter;
mod error;
mod preprocessor;
mod renderer;
pub mod shader;
mod wesl_utils;

#[cfg(feature = "multi-model")]
mod multi_model;

#[cfg(feature = "selection")]
pub mod selection;

use glam::*;
use wgpu_3dgs_core::{
    BufferWrapper, GaussianDisplayMode, GaussianMaxStdDev, GaussianPod, GaussianShDegree,
    GaussianTransformBuffer, GaussianTransformPod, GaussiansBuffer, IterGaussian,
    ModelTransformBuffer, ModelTransformPod,
};

#[cfg(feature = "viewer-selection")]
use wgpu_3dgs_editor::SelectionBuffer;

pub use buffer::*;
pub use camera::*;
pub use depth_sorter::*;
pub use error::*;
pub use preprocessor::*;
pub use renderer::*;

#[cfg(feature = "multi-model")]
pub use multi_model::*;

pub use wgpu_3dgs_core as core;

#[cfg(feature = "editor")]
pub use wgpu_3dgs_editor as editor;

/// The default viewer [`GaussianPod`] type.
pub type DefaultGaussianPod = core::PackedGaussian<core::ShSingle, core::CovSingle>;

/// The default viewer [`DepthSorter`] type.
pub type DefaultDepthSorter = RadixSorter;

/// The default viewer [`DepthSorterWithoutBindGroups`] type.
pub type DefaultDepthSorterWithoutBindGroups = RadixSorter<()>;

/// The 3D Gaussian splatting viewer.
///
/// This provides all the necessary buffers and operations to render 3D Gaussians:
/// - Buffers
///     - [`CameraBuffer`]
///     - [`ModelTransformBuffer`]
///     - [`GaussianTransformBuffer`]
///     - [`GaussiansBuffer`]
///     - [`IndirectArgsBuffer`]
///     - [`DepthSortIndirectArgsBuffer`]
///     - [`IndirectIndicesBuffer`]
///     - [`GaussiansDepthBuffer`]
/// - Operations
///     - [`Preprocessor`]
///     - [`DepthSorter`]
///     - [`Renderer`]
///
/// If you wish to manage these buffers yourself, you do not need to use this struct.
#[derive(Debug)]
pub struct Viewer<G: GaussianPod = DefaultGaussianPod, S: DepthSorter = DefaultDepthSorter> {
    pub camera_buffer: CameraBuffer,
    pub model_transform_buffer: ModelTransformBuffer,
    pub gaussian_transform_buffer: GaussianTransformBuffer,
    pub gaussians_buffer: GaussiansBuffer<G>,
    pub indirect_args_buffer: IndirectArgsBuffer,
    pub depth_sort_indirect_args_buffer: DepthSortIndirectArgsBuffer,
    pub indirect_indices_buffer: IndirectIndicesBuffer,
    pub gaussians_depth_buffer: GaussiansDepthBuffer,
    #[cfg(feature = "viewer-selection")]
    pub selection_buffer: SelectionBuffer,
    #[cfg(feature = "viewer-selection")]
    pub invert_selection_buffer: selection::PreprocessorInvertSelectionBuffer,

    pub preprocessor: Preprocessor<G>,
    pub depth_sorter: S,
    pub renderer: Renderer<G>,
}

impl<G: GaussianPod> Viewer<G, DefaultDepthSorter> {
    /// Create a new viewer.
    ///
    /// The source SH storage degree must match [`GaussianPod::ShDegree`].
    #[allow(
        clippy::result_large_err,
        reason = "Keep the public ViewerCreateError variants unboxed"
    )]
    pub fn new(
        device: &wgpu::Device,
        texture_format: wgpu::TextureFormat,
        gaussians: &impl IterGaussian,
    ) -> Result<Self, ViewerCreateError> {
        Self::new_with_options(
            device,
            texture_format,
            gaussians,
            ViewerCreateOptions::default(),
        )
    }
}

impl<G: GaussianPod, S: DepthSorter> Viewer<G, S> {
    /// Create a new viewer with extra [`ViewerCreateOptions`].
    ///
    /// The source SH storage degree must match [`GaussianPod::ShDegree`].
    #[allow(
        clippy::result_large_err,
        reason = "Keep the public ViewerCreateError variants unboxed"
    )]
    pub fn new_with_options(
        device: &wgpu::Device,
        texture_format: wgpu::TextureFormat,
        gaussians: &impl IterGaussian,
        options: ViewerCreateOptions<G, S>,
    ) -> Result<Self, ViewerCreateError> {
        log::debug!("Creating gaussians buffer");
        let gaussians_buffer =
            GaussiansBuffer::try_new_with_usage(device, gaussians, options.gaussians_buffer_usage)?;

        log::debug!("Creating camera buffer");
        let camera_buffer = CameraBuffer::new(device);

        log::debug!("Creating model transform buffer");
        let model_transform_buffer = ModelTransformBuffer::new(device);

        log::debug!("Creating gaussian transform buffer");
        let gaussian_transform_buffer = GaussianTransformBuffer::new(device);

        log::debug!("Creating indirect args buffer");
        let indirect_args_buffer = IndirectArgsBuffer::new(device);

        log::debug!("Creating depth sort indirect args buffer");
        let depth_sort_indirect_args_buffer = DepthSortIndirectArgsBuffer::new(device);

        // Assuming it is cheap to call `iter_gaussian`.
        let len = gaussians.iter_gaussian().len() as u32;

        log::debug!("Creating indirect indices buffer");
        let indirect_indices_buffer = IndirectIndicesBuffer::new(device, len);

        log::debug!("Creating gaussians depth buffer");
        let gaussians_depth_buffer = GaussiansDepthBuffer::new(device, len);

        #[cfg(feature = "viewer-selection")]
        let selection_buffer = {
            log::debug!("Creating selection buffer");
            SelectionBuffer::new(device, len)
        };

        #[cfg(feature = "viewer-selection")]
        let invert_selection_buffer = {
            log::debug!("Creating invert selection buffer");
            selection::PreprocessorInvertSelectionBuffer::new(device)
        };

        log::debug!("Creating preprocessor");
        let preprocessor = Preprocessor::new(
            device,
            &camera_buffer,
            &model_transform_buffer,
            &gaussian_transform_buffer,
            &gaussians_buffer,
            &indirect_args_buffer,
            &depth_sort_indirect_args_buffer,
            &indirect_indices_buffer,
            &gaussians_depth_buffer,
            #[cfg(feature = "viewer-selection")]
            &selection_buffer,
            #[cfg(feature = "viewer-selection")]
            &invert_selection_buffer,
        )?;

        log::debug!("Creating depth sorter");
        let depth_sorter = {
            let ctx = ViewerCreateDepthSorterFactoryContext {
                device,
                texture_format: &texture_format,
                camera_buffer: &camera_buffer,
                model_transform_buffer: &model_transform_buffer,
                gaussian_transform_buffer: &gaussian_transform_buffer,
                gaussians_buffer: &gaussians_buffer,
                indirect_args_buffer: &indirect_args_buffer,
                depth_sort_indirect_args_buffer: &depth_sort_indirect_args_buffer,
                indirect_indices_buffer: &indirect_indices_buffer,
                gaussians_depth_buffer: &gaussians_depth_buffer,
                #[cfg(feature = "viewer-selection")]
                selection_buffer: &selection_buffer,
                #[cfg(feature = "viewer-selection")]
                invert_selection_buffer: &invert_selection_buffer,
            };

            (options.depth_sorter_factory)(ctx)
        };

        log::debug!("Creating renderer");
        let renderer_options = RendererCreateOptions {
            texture_format,
            depth_stencil: options.depth_stencil,
            color_write_mask: options.color_write_mask,
            cache: options.cache,
        };
        let renderer = Renderer::new(
            device,
            &renderer_options,
            &camera_buffer,
            &model_transform_buffer,
            &gaussian_transform_buffer,
            &gaussians_buffer,
            &indirect_indices_buffer,
        )?;

        log::info!("Viewer created");

        Ok(Self {
            camera_buffer,
            model_transform_buffer,
            gaussian_transform_buffer,
            gaussians_buffer,
            indirect_args_buffer,
            depth_sort_indirect_args_buffer,
            indirect_indices_buffer,
            gaussians_depth_buffer,
            #[cfg(feature = "viewer-selection")]
            selection_buffer,
            #[cfg(feature = "viewer-selection")]
            invert_selection_buffer,

            preprocessor,
            depth_sorter,
            renderer,
        })
    }

    /// Update the camera.
    pub fn update_camera(
        &mut self,
        queue: &wgpu::Queue,
        camera: &impl CameraTrait,
        texture_size: UVec2,
    ) {
        self.camera_buffer.update(queue, camera, texture_size);
    }

    /// Update the camera with [`CameraPod`].
    pub fn update_camera_with_pod(&mut self, queue: &wgpu::Queue, pod: &CameraPod) {
        self.camera_buffer.update_with_pod(queue, pod);
    }

    /// Update the model transform.
    pub fn update_model_transform(
        &mut self,
        queue: &wgpu::Queue,
        pos: Vec3,
        rot: Quat,
        scale: Vec3,
    ) {
        self.model_transform_buffer.update(queue, pos, rot, scale);
    }

    /// Update the model transform with [`ModelTransformPod`].
    pub fn update_model_transform_with_pod(
        &mut self,
        queue: &wgpu::Queue,
        pod: &ModelTransformPod,
    ) {
        self.model_transform_buffer.update_with_pod(queue, pod);
    }

    /// Update the Gaussian transform.
    pub fn update_gaussian_transform(
        &mut self,
        queue: &wgpu::Queue,
        size: f32,
        display_mode: GaussianDisplayMode,
        sh_deg: GaussianShDegree,
        no_sh0: bool,
        max_std_dev: GaussianMaxStdDev,
    ) {
        self.gaussian_transform_buffer.update(
            queue,
            size,
            display_mode,
            sh_deg,
            no_sh0,
            max_std_dev,
        );
    }

    /// Update the Gaussian transform with [`GaussianTransformPod`].
    pub fn update_gaussian_transform_with_pod(
        &mut self,
        queue: &wgpu::Queue,
        pod: &GaussianTransformPod,
    ) {
        self.gaussian_transform_buffer.update_with_pod(queue, pod);
    }

    /// Render the viewer.
    pub fn render(&self, encoder: &mut wgpu::CommandEncoder, texture_view: &wgpu::TextureView) {
        self.preprocessor
            .preprocess(encoder, self.gaussians_buffer.len() as u32);

        self.depth_sorter
            .sort(encoder, &self.depth_sort_indirect_args_buffer);

        self.renderer
            .render(encoder, texture_view, &self.indirect_args_buffer);
    }
}

/// The context for [`DepthSorter`] factory used in [`ViewerCreateOptions`].
///
/// This contains [`wgpu::Device`], [`wgpu::TextureFormat`], and all the buffers [`Viewer`] created
/// before creating the pipelines.
///
/// It is passed into [`ViewerCreateOptions::depth_sorter_factory`] to construct [`DepthSorter`].
pub struct ViewerCreateDepthSorterFactoryContext<'a, G: GaussianPod> {
    pub device: &'a wgpu::Device,
    pub texture_format: &'a wgpu::TextureFormat,

    pub camera_buffer: &'a CameraBuffer,
    pub model_transform_buffer: &'a ModelTransformBuffer,
    pub gaussian_transform_buffer: &'a GaussianTransformBuffer,
    pub gaussians_buffer: &'a GaussiansBuffer<G>,
    pub indirect_args_buffer: &'a IndirectArgsBuffer,
    pub depth_sort_indirect_args_buffer: &'a DepthSortIndirectArgsBuffer,
    pub indirect_indices_buffer: &'a IndirectIndicesBuffer,
    pub gaussians_depth_buffer: &'a GaussiansDepthBuffer,
    #[cfg(feature = "viewer-selection")]
    pub selection_buffer: &'a SelectionBuffer,
    #[cfg(feature = "viewer-selection")]
    pub invert_selection_buffer: &'a selection::PreprocessorInvertSelectionBuffer,
}

/// The options for creating a [`Viewer`] using [`Viewer::new_with_options`].
pub struct ViewerCreateOptions<
    G: GaussianPod = DefaultGaussianPod,
    S: DepthSorter = DefaultDepthSorter,
    SF: FnOnce(ViewerCreateDepthSorterFactoryContext<G>) -> S = fn(
        ViewerCreateDepthSorterFactoryContext<G>,
    ) -> S,
> {
    /// The optional depth stencil state for the renderer.
    pub depth_stencil: Option<wgpu::DepthStencilState>,
    /// The usage for the gaussians buffer.
    pub gaussians_buffer_usage: wgpu::BufferUsages,
    /// The color write mask for the fragment shader target.
    pub color_write_mask: wgpu::ColorWrites,
    /// The pipeline cache for accelerating pipeline creation.
    pub cache: Option<wgpu::PipelineCache>,
    /// The factory for the depth sorter.
    pub depth_sorter_factory: SF,

    pub phantom_data: std::marker::PhantomData<(G, S)>,
}

impl<G: GaussianPod> Default for ViewerCreateOptions<G> {
    fn default() -> Self {
        Self {
            depth_stencil: None,
            gaussians_buffer_usage: GaussiansBuffer::<G>::DEFAULT_USAGES,
            color_write_mask: wgpu::ColorWrites::ALL,
            cache: None,
            depth_sorter_factory: |ctx| {
                DefaultDepthSorter::new(
                    ctx.device,
                    ctx.gaussians_depth_buffer,
                    ctx.indirect_indices_buffer,
                )
            },
            phantom_data: Default::default(),
        }
    }
}
