pub use glam::{ EulerRot, Mat4, Quat, Vec2, Vec3, Vec4 };

/// Rotazione in gradi, come la si legge nella UI.
pub fn euler_deg(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, x.to_radians(), y.to_radians(), z.to_radians())
}

/// Matrice modello: scala, ruota, trasla.
pub fn trs(position: Vec3, rotation: Quat, scale: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(scale, rotation, position)
}

/// Trasforma un punto (w = 1) con una matrice 4x4.
pub fn transform_point(matrix: Mat4, point: Vec3) -> Vec3 {
    let v = matrix * Vec4::new(point.x, point.y, point.z, 1.0);
    Vec3::new(v.x, v.y, v.z)
}

/// Trasforma una direzione (w = 0) con una matrice 4x4.
pub fn transform_vector(matrix: Mat4, vector: Vec3) -> Vec3 {
    let v = matrix * Vec4::new(vector.x, vector.y, vector.z, 0.0);
    Vec3::new(v.x, v.y, v.z)
}

/// Proietta un punto in coordinate normalizzate, dividendo per w.
pub fn project_ndc(matrix: Mat4, point: Vec3) -> Vec3 {
    let v = matrix * Vec4::new(point.x, point.y, point.z, 1.0);
    let w = if v.w.abs() < 1e-6 { 1e-6 } else { v.w };
    Vec3::new(v.x / w, v.y / w, v.z / w)
}
