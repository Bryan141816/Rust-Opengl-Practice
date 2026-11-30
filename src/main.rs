
mod engine;
mod application;

use glam::{Quat, Vec3};

use crate::engine::{Engine, EngineConfig, scene::{Component, Scene, components::Light}};
use crate::engine::scene::components::Camera;

use crate::engine::scene::Transform;
use crate::application::MyApp;
use crate::engine::window::WindowConfig;


fn main() {
    let config = WindowConfig {
        width: 1280,
        height: 720,
        ..WindowConfig::default()
    };
    let engine_config = EngineConfig{ window: config,..Default::default() };
    let mut engine = Engine::new(&engine_config);
    engine.window.set_cursor_mode(engine::input::MouseCursor::Disabled);
    
    let shader = engine.load_shader("shaders/basic.vert", "shaders/basic.frag");

    let mut scene = Scene::new("FrontCamera")
        .node(|root| {
            root.child("Character_Model", |model| {
                model.transform(
                    Transform::new()
                    .position(Vec3::new(0.0, 0.0, 0.0))
                    // .scale(Vec3::splat(0.01))
                );
            });
            root.child("FrontCamera", |camera| {
                        camera.component(Component::camera("FrontCamera", 
                            Camera::new(
                                engine_config.window.width as f32
                                    / engine_config.window.height as f32,
                            ),
                        )).transform(
                            Transform::new()
                                .position(Vec3::new(0.0, 1.5, 2.0))
                                .rotation(Quat::from_rotation_y(0.0_f32.to_radians()))
                        );
            });
            root.child("BackCamera", |camera| {
                        camera.component(Component::camera("BackCamera", 
                            Camera::new(
                                engine_config.window.width as f32
                                    / engine_config.window.height as f32,
                            ),
                        )).transform(
                            Transform::new()
                                .position(Vec3::new(0.0, 1.5, -2.0))
                                .rotation(Quat::from_rotation_y(180.0_f32.to_radians()))
                        );
            });
            root.child("LeftCamera", |camera| {
                        camera.component(Component::camera("LeftCamera", 
                            Camera::new(
                                engine_config.window.width as f32
                                    / engine_config.window.height as f32,
                            ),
                        )).transform(
                            Transform::new()
                                .position(Vec3::new(-2.0, 1.5, 0.0))
                                .rotation(Quat::from_rotation_y(-90.0_f32.to_radians()))
                        );
            });
            root.child("RightCamera", |camera| {
                        camera.component(Component::camera("RightCamera", 
                            Camera::new(
                                engine_config.window.width as f32
                                    / engine_config.window.height as f32,
                            ),
                        )).transform(
                            Transform::new()
                                .position(Vec3::new(2.0, 1.5, 0.0))
                                .rotation(Quat::from_rotation_y(90.0_f32.to_radians()))
                        );
            });


            root.child("LightingRig", |rig| {
                let lights = [
                    (
                        "FrontLight",
                        Vec3::new(0.0, 10.0, 1.0),
                        Quat::IDENTITY,
                    ),
                ];
                for (name, position, rotation) in lights {
                    rig.child(name, |light| {
                        light
                            .transform(
                                Transform::new()
                                    .position(position * 2.0)
                                    .rotation(rotation)
                            )
                            .component(Component::light(
                                name,
                                Light::directional(Vec3::ONE, 0.5),
                            ));
                    });
                }
            });
        })
        .build();

    let root_id = scene.find_node("Character_Model").unwrap().id;

    engine
        .load_gltf_into_scene(
            "assets/models/ellen_joe_zzz.glb",
            &mut scene,
            root_id,
            shader,
        )
        .unwrap();

    engine.load_environment("assets/models/glasshouse_sunset_1k.hdr");
    engine.run(MyApp, scene);
}