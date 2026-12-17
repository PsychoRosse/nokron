use crate::{
    ActiveCamera, Camera, Color, DrawPassDescriptor, MainCamera, Material, Mesh, MeshRenderer,
    RawOrchestrator, RenderItem, RenderQueue, Shader, Space, Transform,
};

use ecs::{
    Find, FindMut, Join, Listener, Plugin, PreRenderStage, Registry, RenderStage, Res, ResMut,
    RuntimeCommands, StartupStage, UpdateStage,
};

use {
    math::{Mat4, Quat, Vec3},
    window::{Axis, Input, Time, WindowResizedEvent},
};

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, registry: &mut Registry) {
        registry.has_res(RenderQueue::default());

        registry
            .has_system(StartupStage, demo_scene_startup_system)
            .has_system(StartupStage, camera_renderer_startup);

        registry
            .has_system(PreRenderStage, update_render_target_system)
            .has_system(PreRenderStage, gpu_camera_update)
            .has_system(PreRenderStage, render_queue_system);

        registry
            .has_system(RenderStage, render_update)
            .has_system(UpdateStage, free_camera_move_system);
    }
}

fn demo_scene_startup_system(mut commands: RuntimeCommands) {
    commands
        .spawn((
            Transform::from_position(Vec3::unchecked_new(0.0, 0.0, -10.0)),
            MeshRenderer::new(
                Mesh::cube(),
                Material::new(Color::RED),
                Shader::new(
                    include_str!("../../../../../nokron-resources/wgsl/vertex.wgsl"),
                    include_str!("../../../../../nokron-resources/wgsl/fragment.wgsl"),
                ),
            ),
        ))
        .unwrap();
}

fn camera_renderer_startup(mut commands: RuntimeCommands, orcshest: Res<RawOrchestrator>) {
    let camera = MainCamera::new(
        Camera::default(),
        orcshest.create_gpu_camera(Mat4::IDENTITY),
    );

    commands
        .spawn((Transform::default(), camera, ActiveCamera))
        .unwrap();
}

fn free_camera_move_system(
    time: Res<Time>,
    input: Res<Input>,
    mut transforms: FindMut<Transform>,
    active: Find<ActiveCamera>,
) {
    const HORIZONTAL_SENS: f32 = 100.0;
    const VERTICAL_SENS: f32 = 100.0;
    const MOVE_SPEED: f32 = 10.0;

    for (_, (transform, _)) in (&mut transforms, &active).iter() {
        let delta = time.delta();

        let yaw = Quat::unchecked_from_axis_angle(
            Vec3::UP,
            input.axis(Axis::LookX) * HORIZONTAL_SENS * delta,
        );

        let pitch = Quat::unchecked_from_axis_angle(
            Vec3::RIGHT,
            input.axis(Axis::LookY) * VERTICAL_SENS * delta,
        );

        let direction = transform.forward() * input.axis(Axis::MoveY) * MOVE_SPEED * delta
            + transform.left() * input.axis(Axis::MoveX) * MOVE_SPEED * delta
            + transform.up() * input.axis(Axis::MoveZ) * MOVE_SPEED * delta;

        transform.translate(direction, Space::Global);
        transform.set_rotation(yaw * transform.rotation() * pitch);
    }
}

fn update_render_target_system(
    mut orchest: ResMut<RawOrchestrator>,
    event: Listener<WindowResizedEvent>,
) {
    for event in event.iter() {
        orchest.resize(event.size());
    }
}

fn gpu_camera_update(
    event: Listener<WindowResizedEvent>,
    orchest: Res<RawOrchestrator>,
    mut camera: FindMut<MainCamera>,
    transform: Find<Transform>,
    active: Find<ActiveCamera>,
) {
    for (_, (camera, transform, _)) in (&mut camera, &transform, &active).iter() {
        for event in event.iter() {
            camera.set_aspect_from_surface(event.size());
        }

        camera.update(
            orchest.device(),
            camera.view_projection_matrix(transform.inverse_matrix()),
        );
    }
}

fn render_queue_system(
    mut queue: ResMut<RenderQueue>,
    orcshest: Res<RawOrchestrator>,
    transforms: Find<Transform>,
    renderers: Find<MeshRenderer>,
) {
    queue.clear();

    for (_, (transform, mesh_renderer)) in (&transforms, &renderers).iter() {
        queue.push(RenderItem::new(
            orcshest.create_gpu_mesh(mesh_renderer.mesh()),
            orcshest.create_gpu_model(transform.matrix()),
            orcshest.create_gpu_material(mesh_renderer.material(), mesh_renderer.shader()),
        ));
    }
}

fn render_update(
    orchest: Res<RawOrchestrator>,
    queue: Res<RenderQueue>,
    mut camera: FindMut<MainCamera>,
    active: Find<ActiveCamera>,
) {
    for (_, (camera, _)) in (&mut camera, &active).iter() {
        if let Ok(mut frame) = orchest.begin_frame() {
            frame.render_pass(
                DrawPassDescriptor {
                    color: Color::BLACK,
                },
                |pass| {
                    pass.set_camera(camera.raw());

                    for item in queue.iter() {
                        pass.set_pipeline(item.pipeline());

                        pass.draw(item.mesh(), item.material(), item.model());
                    }
                },
            );

            orchest.end_frame(frame);
        }
    }
}
