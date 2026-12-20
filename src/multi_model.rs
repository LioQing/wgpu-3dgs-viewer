use std::{collections::HashMap, hash::Hash};

use crate::*;

/// The buffers for [`Viewer`] related to the world.
#[derive(Debug)]
pub struct MultiModelViewerWorldBuffers {
    pub camera_buffer: CameraBuffer,
    pub gaussian_transform_buffer: GaussianTransformBuffer,
}

impl MultiModelViewerWorldBuffers {
    /// Create a new viewer world buffers.
    pub fn new(device: &wgpu::Device) -> Self {
        log::debug!("Creating camera buffer");
        let camera_buffer = CameraBuffer::new(device);

        log::debug!("Creating gaussian transform buffer");
        let gaussian_transform_buffer = GaussianTransformBuffer::new(device);

        Self {
            camera_buffer,
            gaussian_transform_buffer,
        }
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
}

/// The buffers for [`Viewer`] related to the Guassian model.
#[derive(Debug)]
pub struct MultiModelViewerGaussianBuffers<G: GaussianPod = DefaultGaussianPod> {
    pub model_transform_buffer: ModelTransformBuffer,
    pub gaussians_buffer: GaussiansBuffer<G>,
    pub indirect_args_buffer: IndirectArgsBuffer,
    pub depth_sort_indirect_args_buffer: DepthSortIndirectArgsBuffer,
    pub indirect_indices_buffer: IndirectIndicesBuffer,
    pub gaussians_depth_buffer: GaussiansDepthBuffer,
    #[cfg(feature = "viewer-selection")]
    pub selection_buffer: SelectionBuffer,
    #[cfg(feature = "viewer-selection")]
    pub invert_selection_buffer: selection::PreprocessorInvertSelectionBuffer,
}

impl<G: GaussianPod> MultiModelViewerGaussianBuffers<G> {
    /// Create a new viewer Gaussian buffers.
    ///
    /// The source SH storage degree must match [`GaussianPod::ShDegree`].
    pub fn new(
        device: &wgpu::Device,
        gaussians: &impl IterGaussian,
    ) -> Result<Self, core::ShDegreeMismatchError> {
        Self::new_with(device, GaussiansBuffer::<G>::DEFAULT_USAGES, gaussians)
    }

    /// Create a new viewer Gaussian buffers with custom gaussians buffer usage.
    ///
    /// The source SH storage degree must match [`GaussianPod::ShDegree`].
    pub fn new_with(
        device: &wgpu::Device,
        gaussians_buffer_usage: wgpu::BufferUsages,
        gaussians: &impl IterGaussian,
    ) -> Result<Self, core::ShDegreeMismatchError> {
        log::debug!("Creating gaussians buffer");
        let gaussians_buffer =
            GaussiansBuffer::try_new_with_usage(device, gaussians, gaussians_buffer_usage)?;

        log::debug!("Creating model transform buffer");
        let model_transform_buffer = ModelTransformBuffer::new(device);

        log::debug!("Creating indirect args buffer");
        let indirect_args_buffer = IndirectArgsBuffer::new(device);

        log::debug!("Creating depth sort indirect args buffer");
        let depth_sort_indirect_args_buffer = DepthSortIndirectArgsBuffer::new(device);

        // Assume it is cheap to call `iter_gaussian`.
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

        Ok(Self {
            model_transform_buffer,
            gaussians_buffer,
            indirect_args_buffer,
            depth_sort_indirect_args_buffer,
            indirect_indices_buffer,
            gaussians_depth_buffer,
            #[cfg(feature = "viewer-selection")]
            selection_buffer,
            #[cfg(feature = "viewer-selection")]
            invert_selection_buffer,
        })
    }

    /// Create a new viewer Gaussian buffers with only the count.
    pub fn new_empty(device: &wgpu::Device, count: usize) -> Self {
        Self::new_empty_with(device, count, GaussiansBuffer::<G>::DEFAULT_USAGES)
    }

    /// Create a new viewer Gaussian buffers with only the count and custom gaussians buffer usage.
    pub fn new_empty_with(
        device: &wgpu::Device,
        count: usize,
        gaussians_buffer_usage: wgpu::BufferUsages,
    ) -> Self {
        log::debug!("Creating model transform buffer");
        let model_transform_buffer = ModelTransformBuffer::new(device);

        log::debug!("Creating gaussians buffer");
        let gaussians_buffer =
            GaussiansBuffer::new_empty_with_usage(device, count, gaussians_buffer_usage);

        log::debug!("Creating indirect args buffer");
        let indirect_args_buffer = IndirectArgsBuffer::new(device);

        log::debug!("Creating depth sort indirect args buffer");
        let depth_sort_indirect_args_buffer = DepthSortIndirectArgsBuffer::new(device);

        log::debug!("Creating indirect indices buffer");
        let indirect_indices_buffer = IndirectIndicesBuffer::new(device, count as u32);

        log::debug!("Creating gaussians depth buffer");
        let gaussians_depth_buffer = GaussiansDepthBuffer::new(device, count as u32);

        #[cfg(feature = "viewer-selection")]
        let selection_buffer = {
            log::debug!("Creating selection buffer");
            SelectionBuffer::new(device, count as u32)
        };

        #[cfg(feature = "viewer-selection")]
        let invert_selection_buffer = {
            log::debug!("Creating invert selection buffer");
            selection::PreprocessorInvertSelectionBuffer::new(device)
        };

        Self {
            model_transform_buffer,
            gaussians_buffer,
            indirect_args_buffer,
            depth_sort_indirect_args_buffer,
            indirect_indices_buffer,
            gaussians_depth_buffer,
            #[cfg(feature = "viewer-selection")]
            selection_buffer,
            #[cfg(feature = "viewer-selection")]
            invert_selection_buffer,
        }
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
}

/// The bind groups for [`MultiModelViewer`].
#[derive(Debug)]
pub struct MultiModelViewerBindGroups<
    S: DepthSorterWithoutBindGroups = DefaultDepthSorterWithoutBindGroups,
> {
    pub preprocessor: wgpu::BindGroup,
    pub depth_sorter: S::BindGroups,
    pub renderer: wgpu::BindGroup,
}

impl<S: DepthSorterWithoutBindGroups> MultiModelViewerBindGroups<S> {
    /// Create a new viewer bind groups.
    pub fn new<G: GaussianPod>(
        device: &wgpu::Device,
        preprocessor: &Preprocessor<G, ()>,
        depth_sorter: &S,
        renderer: &Renderer<G, ()>,
        gaussian_buffers: &MultiModelViewerGaussianBuffers<G>,
        world_buffers: &MultiModelViewerWorldBuffers,
    ) -> Self {
        let preprocessor = preprocessor.create_bind_group(
            device,
            &world_buffers.camera_buffer,
            &gaussian_buffers.model_transform_buffer,
            &world_buffers.gaussian_transform_buffer,
            &gaussian_buffers.gaussians_buffer,
            &gaussian_buffers.indirect_args_buffer,
            &gaussian_buffers.depth_sort_indirect_args_buffer,
            &gaussian_buffers.indirect_indices_buffer,
            &gaussian_buffers.gaussians_depth_buffer,
            #[cfg(feature = "viewer-selection")]
            &gaussian_buffers.selection_buffer,
            #[cfg(feature = "viewer-selection")]
            &gaussian_buffers.invert_selection_buffer,
        );
        let depth_sorter = depth_sorter.create_bind_groups(
            device,
            &gaussian_buffers.gaussians_depth_buffer,
            &gaussian_buffers.indirect_indices_buffer,
            &gaussian_buffers.indirect_args_buffer,
        );
        let renderer = renderer.create_bind_group(
            device,
            &world_buffers.camera_buffer,
            &gaussian_buffers.model_transform_buffer,
            &world_buffers.gaussian_transform_buffer,
            &gaussian_buffers.gaussians_buffer,
            &gaussian_buffers.indirect_indices_buffer,
        );

        Self {
            preprocessor,
            depth_sorter,
            renderer,
        }
    }
}

/// The model of the [`MultiModelViewer`].
#[derive(Debug)]
pub struct MultiModelViewerModel<
    G: GaussianPod = DefaultGaussianPod,
    S: DepthSorterWithoutBindGroups = DefaultDepthSorterWithoutBindGroups,
> {
    /// Buffers for the model.
    pub gaussian_buffers: MultiModelViewerGaussianBuffers<G>,

    /// Bind groups for the model.
    pub bind_groups: MultiModelViewerBindGroups<S>,
}

/// The 3D Gaussian splatting viewer for multiple models.
#[derive(Debug)]
pub struct MultiModelViewer<
    G: GaussianPod = DefaultGaussianPod,
    S: DepthSorterWithoutBindGroups = DefaultDepthSorterWithoutBindGroups,
    K: Hash + std::cmp::Eq = String,
> {
    pub models: HashMap<K, MultiModelViewerModel<G, S>>,
    pub world_buffers: MultiModelViewerWorldBuffers,
    pub preprocessor: Preprocessor<G, ()>,
    pub depth_sorter: S,
    pub renderer: Renderer<G, ()>,

    /// The usage for the gaussians buffer when [`MultiModelViewer::insert_model`] is called.
    ///
    /// Can be overridden when inserting model using [`MultiModelViewer::insert_model_with`].
    // If there are more than one of these default, maybe create something like InsertModelOptions
    pub gaussians_buffer_usage: wgpu::BufferUsages,
}

impl<G: GaussianPod, K: Hash + std::cmp::Eq>
    MultiModelViewer<G, DefaultDepthSorterWithoutBindGroups, K>
{
    /// Create a new viewer.
    #[allow(
        clippy::result_large_err,
        reason = "Keep the public ViewerCreateError variants unboxed"
    )]
    pub fn new(
        device: &wgpu::Device,
        texture_format: wgpu::TextureFormat,
    ) -> Result<Self, ViewerCreateError> {
        Self::new_with_options(
            device,
            texture_format,
            MultiModelViewerCreateOptions::default(),
        )
    }
}

impl<G: GaussianPod, S: DepthSorterWithoutBindGroups, K: Hash + std::cmp::Eq>
    MultiModelViewer<G, S, K>
{
    /// Create a new viewer with extra [`ViewerCreateOptions`].
    ///
    /// Note that only [`ViewerCreateOptions::gaussians_buffer_usage`] is used when inserting models
    /// with [`MultiModelViewer::insert_model`]. You can also override the usage using
    /// [`MultiModelViewer::insert_model_with`].
    #[allow(
        clippy::result_large_err,
        reason = "Keep the public ViewerCreateError variants unboxed"
    )]
    pub fn new_with_options(
        device: &wgpu::Device,
        texture_format: wgpu::TextureFormat,
        options: MultiModelViewerCreateOptions<G, S>,
    ) -> Result<Self, ViewerCreateError> {
        let models = HashMap::new();

        log::debug!("Creating world buffers");
        let world_buffers = MultiModelViewerWorldBuffers::new(device);

        log::debug!("Creating preprocessor");
        let preprocessor = Preprocessor::new_without_bind_group(device)?;

        log::debug!("Creating depth sorter");
        let depth_sorter = {
            let ctx = MultiModelViewerCreateDepthSorterFactoryContext {
                device,
                texture_format: &texture_format,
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
        let renderer = Renderer::new_without_bind_group(device, &renderer_options)?;

        log::info!("Viewer created");

        Ok(Self {
            models,
            world_buffers,
            preprocessor,
            depth_sorter,
            renderer,

            gaussians_buffer_usage: options.gaussians_buffer_usage,
        })
    }

    /// Insert a new model to the viewer.
    ///
    /// Returns an error without replacing an existing model if the source SH storage
    /// degree does not match [`GaussianPod::ShDegree`].
    pub fn insert_model(
        &mut self,
        device: &wgpu::Device,
        key: K,
        gaussians: &impl IterGaussian,
    ) -> Result<Option<MultiModelViewerModel<G, S>>, core::ShDegreeMismatchError> {
        self.insert_model_with(device, key, self.gaussians_buffer_usage, gaussians)
    }

    /// Insert a new model to the viewer with custom gaussians buffer usage.
    ///
    /// This ignores [`MultiModelViewer::gaussians_buffer_usage`], and instead uses the provided
    /// usage in the argument.
    ///
    /// Returns an error without replacing an existing model if the source SH storage
    /// degree does not match [`GaussianPod::ShDegree`].
    pub fn insert_model_with(
        &mut self,
        device: &wgpu::Device,
        key: K,
        gaussians_buffer_usage: wgpu::BufferUsages,
        gaussians: &impl IterGaussian,
    ) -> Result<Option<MultiModelViewerModel<G, S>>, core::ShDegreeMismatchError> {
        let gaussian_buffers =
            MultiModelViewerGaussianBuffers::new_with(device, gaussians_buffer_usage, gaussians)?;
        let bind_groups = MultiModelViewerBindGroups::new(
            device,
            &self.preprocessor,
            &self.depth_sorter,
            &self.renderer,
            &gaussian_buffers,
            &self.world_buffers,
        );
        Ok(self.models.insert(
            key,
            MultiModelViewerModel {
                gaussian_buffers,
                bind_groups,
            },
        ))
    }

    /// Remove a model from the viewer.
    pub fn remove_model(&mut self, key: &K) -> Option<MultiModelViewerModel<G, S>> {
        self.models.remove(key)
    }

    /// Update the camera.
    pub fn update_camera(
        &mut self,
        queue: &wgpu::Queue,
        camera: &impl CameraTrait,
        texture_size: UVec2,
    ) {
        self.world_buffers
            .update_camera(queue, camera, texture_size);
    }

    /// Update the camera with [`CameraPod`].
    pub fn update_camera_with_pod(&mut self, queue: &wgpu::Queue, pod: &CameraPod) {
        self.world_buffers.update_camera_with_pod(queue, pod);
    }

    /// Update the model transform.
    pub fn update_model_transform(
        &mut self,
        queue: &wgpu::Queue,
        key: &K,
        pos: Vec3,
        rot: Quat,
        scale: Vec3,
    ) -> Result<(), MultiModelViewerAccessError> {
        self.models
            .get_mut(key)
            .ok_or(MultiModelViewerAccessError::ModelNotFound)?
            .gaussian_buffers
            .update_model_transform(queue, pos, rot, scale);
        Ok(())
    }

    /// Update the model transform with [`ModelTransformPod`].
    pub fn update_model_transform_with_pod(
        &mut self,
        queue: &wgpu::Queue,
        key: &K,
        pod: &ModelTransformPod,
    ) -> Result<(), MultiModelViewerAccessError> {
        self.models
            .get_mut(key)
            .ok_or(MultiModelViewerAccessError::ModelNotFound)?
            .gaussian_buffers
            .update_model_transform_with_pod(queue, pod);
        Ok(())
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
        self.world_buffers.update_gaussian_transform(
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
        self.world_buffers
            .update_gaussian_transform_with_pod(queue, pod);
    }

    /// Render the viewer.
    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        texture_view: &wgpu::TextureView,
        keys: &[&K],
    ) -> Result<(), MultiModelViewerAccessError> {
        let models = keys
            .iter()
            .map(|key| {
                self.models
                    .get(key)
                    .ok_or(MultiModelViewerAccessError::ModelNotFound)
            })
            .collect::<Result<Vec<_>, _>>()?;

        for model in models.iter() {
            self.preprocessor.preprocess(
                encoder,
                &model.bind_groups.preprocessor,
                model.gaussian_buffers.gaussians_buffer.len() as u32,
            );

            self.depth_sorter.sort(
                encoder,
                &model.bind_groups.depth_sorter,
                &model.gaussian_buffers.depth_sort_indirect_args_buffer,
            );
        }

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Multi Model Viewer Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: texture_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                ..Default::default()
            });

            for model in models.iter() {
                self.renderer.render_with_pass(
                    &mut render_pass,
                    &model.bind_groups.renderer,
                    &model.gaussian_buffers.indirect_args_buffer,
                );
            }
        }

        Ok(())
    }
}

/// The context for [`DepthSorterWithoutBindGroups`] factory used in
/// [`MultiModelViewerCreateOptions`].
///
/// This contains [`wgpu::Device`] and [`wgpu::TextureFormat`].
///
/// It is passed into [`MultiModelViewerCreateOptions::depth_sorter_factory`] to
/// construct [`DepthSorterWithoutBindGroups`].
#[derive(Debug, Clone)]
pub struct MultiModelViewerCreateDepthSorterFactoryContext<'a> {
    pub device: &'a wgpu::Device,
    pub texture_format: &'a wgpu::TextureFormat,
}

/// The options for creating a [`MultiModelViewer`] using [`MultiModelViewer::new_with_options`].
pub struct MultiModelViewerCreateOptions<
    G: GaussianPod = DefaultGaussianPod,
    S: DepthSorterWithoutBindGroups = DefaultDepthSorterWithoutBindGroups,
    SF: FnOnce(MultiModelViewerCreateDepthSorterFactoryContext) -> S = fn(
        MultiModelViewerCreateDepthSorterFactoryContext,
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

impl<G: GaussianPod> Default for MultiModelViewerCreateOptions<G> {
    fn default() -> Self {
        Self {
            depth_stencil: None,
            gaussians_buffer_usage: GaussiansBuffer::<G>::DEFAULT_USAGES,
            color_write_mask: wgpu::ColorWrites::ALL,
            cache: None,
            depth_sorter_factory: |ctx| {
                DefaultDepthSorterWithoutBindGroups::new_without_bind_groups(ctx.device)
            },
            phantom_data: Default::default(),
        }
    }
}
