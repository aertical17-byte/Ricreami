use crate::math::{ Mat4, Vec3 };
use crate::scene::Scene;
use serde::Serialize;

pub struct CameraMatrices {
    pub view: Mat4,
    pub projection: Mat4,
    pub view_projection: Mat4,
}

/// Matrici camera right-handed: guarda verso il target, +Y in alto.
///
/// Costruite a mano (colonne esplicite) invece di affidarsi a helper della
/// libreria di matematica, così il comportamento resta verificabile qui.
pub fn camera_matrices(scene: &Scene, width: u32, height: u32) -> CameraMatrices {
    let eye = scene.camera.eye();
    let target = scene.camera.target;
    let up = Vec3::Y;

    let forward = ( target - eye ).normalize();
    let right = forward.cross( up ).normalize();
    let up_axis = right.cross( forward );

    // Column-major: le prime tre colonne sono gli assi della camera.
    let view = Mat4::from_cols_array( &[
        right.x, up_axis.x, -forward.x, 0.0,
        right.y, up_axis.y, -forward.y, 0.0,
        right.z, up_axis.z, -forward.z, 0.0,
        -right.dot( eye ), -up_axis.dot( eye ), forward.dot( eye ), 1.0,
    ] );

    let aspect = width as f32 / height.max( 1 ) as f32;
    let scale = 1.0 / ( scene.camera.fov_y * 0.5 ).tan();
    let range = scene.camera.near - scene.camera.far;

    let projection = Mat4::from_cols_array( &[
        scale / aspect, 0.0, 0.0, 0.0,
        0.0, scale, 0.0, 0.0,
        0.0, 0.0, ( scene.camera.far + scene.camera.near ) / range, -1.0,
        0.0, 0.0, ( 2.0 * scene.camera.far * scene.camera.near ) / range, 0.0,
    ] );

    CameraMatrices { view, projection, view_projection: projection * view }
}

#[derive(Clone, Debug, Serialize)]
pub struct ProjectedObject {
    pub id: u64,
    pub name: String,
    pub color: [u8; 3],
    pub polygons: Vec<Vec<[i32; 2]>>,
}

/// Proiezione CPU: trasforma i vertici in coordinate schermo per il disegno vettoriale.
pub fn project_scene(scene: &Scene, width: u32, height: u32) -> Vec<ProjectedObject> {
    let mvp = camera_matrices( scene, width, height ).view_projection;
    let mut all = Vec::new();
    for object in &scene.objects {
        if !object.visible || object.mesh.vertices.is_empty() { continue; }
        let world = scene.matrix_for( object );
        let matrix = mvp * world;
        let mut points = Vec::with_capacity( object.mesh.vertices.len() );
        for vertex in &object.mesh.vertices {
            let p = crate::math::project_ndc( matrix, *vertex );
            points.push( [
                ( ( p.x * 0.5 + 0.5 ) * width as f32 ) as i32,
                ( ( 0.5 - p.y * 0.5 ) * height as f32 ) as i32,
            ] );
        }
        let color = [
            ( object.material.base_color[0].clamp( 0.0, 1.0 ) * 255.0 ) as u8,
            ( object.material.base_color[1].clamp( 0.0, 1.0 ) * 255.0 ) as u8,
            ( object.material.base_color[2].clamp( 0.0, 1.0 ) * 255.0 ) as u8,
        ];
        let mut polygons: Vec<Vec<[i32; 2]>> = object.mesh.faces.iter()
            .filter_map( |face| {
                let mut poly: Vec<[i32; 2]> = face.iter().map( |&i| points[i as usize] ).collect();
                poly.sort();
                poly.dedup();
                if poly.len() >= 3 { Some( poly ) } else { None }
            } )
            .collect();
        let area = |poly: &Vec<[i32; 2]>| -> i64 {
            let mut a = 0i64;
            for i in 0..poly.len() {
                let p = poly[i];
                let q = poly[( i + 1 ) % poly.len()];
                a += p[0] as i64 * q[1] as i64 - q[0] as i64 * p[1] as i64;
            }
            a
        };
        polygons.sort_by_key( |p| area( p ) );
        all.push( ProjectedObject {
            id: object.id,
            name: object.name.clone(),
            color,
            polygons,
        } );
    }
    all
}

pub fn project_point(scene: &Scene, point: Vec3, width: u32, height: u32) -> [i32; 2] {
    let mvp = camera_matrices( scene, width, height ).view_projection;
    let p = crate::math::project_ndc( mvp, point );
    [
        ( ( p.x * 0.5 + 0.5 ) * width as f32 ) as i32,
        ( ( 0.5 - p.y * 0.5 ) * height as f32 ) as i32,
    ]
}

/// Shading piatto con luce direzionale + ambient, scritto a mano sul buffer RGB.
pub fn render_to_image(scene: &Scene, width: u32, height: u32) -> Vec<u8> {
    let mut buf = vec![ 28u8; ( width * height * 3 ) as usize ];
    let mvp = camera_matrices( scene, width, height ).view_projection;
    let sun_dir = Vec3::new( 0.5, 1.0, 0.35 ).normalize();
    let ambient = 0.35f32;

    for object in &scene.objects {
        if !object.visible || object.mesh.faces.is_empty() { continue; }
        let normals = object.mesh.face_normals();
        let matrix = mvp * scene.matrix_for( object );
        let normal_matrix = scene.matrix_for( object );
        let pts: Vec<Vec3> = object.mesh.vertices.iter()
            .map( |v| crate::math::project_ndc( matrix, *v ) )
            .collect();
        for ( fi, face ) in object.mesh.faces.iter().enumerate() {
            let n = crate::math::transform_vector( normal_matrix, normals[fi] ).normalize();
            let diff = n.dot( sun_dir ).max( 0.0 );
            let light = ( ambient + diff * 0.65 ).min( 1.0 );
            let r = ( object.material.base_color[0] * light * 255.0 ) as u8;
            let g = ( object.material.base_color[1] * light * 255.0 ) as u8;
            let b = ( object.material.base_color[2] * light * 255.0 ) as u8;
            let p: Vec<[i32; 2]> = face.iter().map( |&i| [
                ( ( pts[i as usize].x * 0.5 + 0.5 ) * width as f32 ) as i32,
                ( ( 0.5 - pts[i as usize].y * 0.5 ) * height as f32 ) as i32,
            ] ).collect();
            fill_triangle( &mut buf, width, height, &p, [ r, g, b ], fi as u32 );
        }
    }
    buf
}

fn edge(a: [i32; 2], b: [i32; 2], p: [i32; 2]) -> i64 {
    ( b[0] - a[0] ) as i64 * ( p[1] - a[1] ) as i64
        - ( b[1] - a[1] ) as i64 * ( p[0] - a[0] ) as i64
}

fn fill_triangle(buf: &mut [u8], width: u32, height: u32, tri: &[[i32; 2]], color: [u8; 3], z: u32) {
    if tri.len() != 3 { return; }
    let [a, b, c] = [ tri[0], tri[1], tri[2] ];
    let min_x = a[0].min( b[0] ).min( c[0] ).max( 0 );
    let max_x = a[0].max( b[0] ).max( c[0] ).min( width as i32 - 1 );
    let min_y = a[1].min( b[1] ).min( c[1] ).max( 0 );
    let max_y = a[1].max( b[1] ).max( c[1] ).min( height as i32 - 1 );
    let area = edge( a, b, c );
    if area == 0 { return; }
    let _ = width;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = [ x, y ];
            let ( w0, w1, w2 ) = (
                edge( b, c, p ),
                edge( c, a, p ),
                edge( a, b, p ),
            );
            let inside = if area > 0 {
                w0 >= 0 && w1 >= 0 && w2 >= 0
            } else {
                w0 <= 0 && w1 <= 0 && w2 <= 0
            };
            if inside {
                let i = ( y as usize * width as usize + x as usize ) * 3;
                buf[i] = color[0];
                buf[i + 1] = color[1];
                buf[i + 2] = color[2];
            }
        }
    }
    let _ = z;
}

pub fn render_png(scene: &Scene, width: u32, height: u32, path: &std::path::Path) -> Result<(), String> {
    let rgb = render_to_image( scene, width, height );
    let mut rgba = Vec::with_capacity( width as usize * height as usize * 4 );
    for pixel in rgb.chunks_exact( 3 ) {
        rgba.extend_from_slice( &[ pixel[0], pixel[1], pixel[2], 255 ] );
    }
    image::save_buffer_with_format(
        path, &rgba, width, height,
        image::ColorType::Rgba8, image::ImageFormat::Png,
    ).map_err( |e| e.to_string() )
}
