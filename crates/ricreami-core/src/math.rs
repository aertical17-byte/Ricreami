pub use glam::{ EulerRot, Mat4, Quat, Vec2, Vec3, Vec4 };

/// Rotazione in gradi, come la si legge nella UI.
pub fn euler_deg(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, x.to_radians(), y.to_radians(), z.to_radians())
}

/// Matrice modello: scala, ruota, trasla (colonne esplicite).
pub fn trs(position: Vec3, rotation: Quat, scale: Vec3) -> Mat4 {
    let q = rotation.to_array();
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let (x2, y2, z2) = (x + x, y + y, z + z);
    let (xx, xy, xz) = (x * x2, x * y2, x * z2);
    let (yy, yz, zz) = (y * y2, y * z2, z * z2);
    let (wx, wy, wz) = (w * x2, w * y2, w * z2);

    let (sx, sy, sz) = (scale.x, scale.y, scale.z);
    Mat4::from_cols_array(&[
        (1.0 - (yy + zz)) * sx, (xy + wz) * sx, (xz - wy) * sx, 0.0,
        (xy - wz) * sy, (1.0 - (xx + zz)) * sy, (yz + wx) * sy, 0.0,
        (xz + wy) * sz, (yz - wx) * sz, (1.0 - (xx + yy)) * sz, 0.0,
        position.x, position.y, position.z, 1.0,
    ])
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
