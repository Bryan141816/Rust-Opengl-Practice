use glam::{EulerRot, Quat, Vec3, camera};

use crate::engine::{
    Application, input::Key, scene::Scene, time::Time, window::Window,
};

const CAMERA_SENSITIVITY: f32 = 0.1;
const CAMERA_SPEED: f32 = 3.0;


pub struct MyApp;

impl Application for MyApp {
    
    fn update(
        &mut self,
        scene: &mut Scene,
        window: &mut dyn Window,
        time: &Time
    ) {
        
        let rotation_speed = 5.0; // radians per second
        let delta_time = time.delta_time();
        window.set_title(&format!("FPS: {:.0}", time.fps()));
        
        // {
        //     let mut light = scene.find_node_mut("FrontLight").unwrap();

        //     let new_rotation = light.transform.rotation
        //         * Quat::from_rotation_y(rotation_speed * delta_time);

        //     light.transform.set_rotation(new_rotation);
        // }
        if let Some(mut model) = scene.find_node_mut("Character_Model") {
            let rotation_speed = 2.0;
            let rotation_amount = rotation_speed * delta_time;

            let mut rotation = Quat::IDENTITY;

            if window.is_key_pressed(Key::Left) {
                rotation *= Quat::from_rotation_y(rotation_amount);
            }

            if window.is_key_pressed(Key::Right) {
                rotation *= Quat::from_rotation_y(-rotation_amount);
            }

            if window.is_key_pressed(Key::Up) {
                rotation *= Quat::from_rotation_x(rotation_amount);
            }

            if window.is_key_pressed(Key::Down) {
                rotation *= Quat::from_rotation_x(-rotation_amount);
            }

            model.transform.rotation *= rotation;
        }
        if window.is_key_pressed(Key::Num1) {
            scene.set_active_camera("FrontCamera");
        }
        if window.is_key_pressed(Key::Num2) {
            scene.set_active_camera("BackCamera");
        }
        if window.is_key_pressed(Key::Num3) {
            scene.set_active_camera("LeftCamera");
        }
        if window.is_key_pressed(Key::Num4) {
            scene.set_active_camera("RightCamera");
        }
        let mouse = window.mouse_delta();
        let mut camera = scene.find_node_mut(&scene.active_camera).unwrap();

        let (mut yaw, mut pitch, _roll) = camera.transform.rotation.to_euler(EulerRot::YXZ);

        yaw -= mouse.x as f32 * CAMERA_SENSITIVITY.to_radians();
        pitch += mouse.y as f32 * CAMERA_SENSITIVITY.to_radians();

        pitch = pitch.clamp(
            -89.0_f32.to_radians(),
            89.0_f32.to_radians(),
        );



        let direction = camera.transform.direction();

        let right = direction
            .cross(Vec3::Y)
            .normalize();

        let velocity = 3.0 * delta_time;

        if window.is_key_pressed(Key::Escape) {
            window.set_should_close(true);
        }

        if window.is_key_pressed(Key::W) {
            camera.transform.position += direction * velocity;
        }

        if window.is_key_pressed(Key::S) {
            camera.transform.position -= direction * velocity;
        }

        if window.is_key_pressed(Key::A) {
            camera.transform.position -= right * velocity;
        }

        if window.is_key_pressed(Key::D) {
            camera.transform.position += right * velocity;
        }

        if window.is_key_pressed(Key::Space) {
            camera.transform.position.y += velocity;
        }

        if window.is_key_pressed(Key::LeftShift) {
            camera.transform.position.y -= velocity;
        }

        let new_rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
        camera.transform.rotation = new_rotation;
    }
}