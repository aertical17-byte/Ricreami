pub use glam::{ EulerRot, Mat4, Quat, Vec2, Vec3, Vec4 };

/// Rotazione in gradi, come la si legge nella UI.
pub fn euler_deg(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, x.to_radians(), y.to_radians(), z.to_radians())
}

/// Matrice modello: scala, ruota, trasla.
pub fn trs(position: Vec3, rotation: Quat, scale: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(scale, rotation, position)
}
