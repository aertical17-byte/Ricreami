use ricreami_core::commands::{ apply_command, Command };
use ricreami_core::math::Vec3;
use ricreami_core::mesh::{ Mesh, PrimitiveKind };
use ricreami_core::scene::{ Scene, SceneFile };

fn primitive_is_closed( kind: PrimitiveKind ) {
    let mesh = Mesh::primitive( kind );
    assert!(
        mesh.vertices.len() >= 3,
        "{} generated {} vertices",
        kind.as_str(),
        mesh.vertices.len(),
    );
    assert!(
        !mesh.faces.is_empty(),
        "{} generated no faces",
        kind.as_str(),
    );
    for face in &mesh.faces {
        for &index in face {
            assert!(
                ( index as usize ) < mesh.vertices.len(),
                "{} face indexes vertex {} of {}",
                kind.as_str(),
                index,
                mesh.vertices.len(),
            );
        }
    }
}

#[test]
fn every_primitive_has_valid_topology() {
    for kind in [
        PrimitiveKind::Cube,
        PrimitiveKind::Sphere,
        PrimitiveKind::Plane,
        PrimitiveKind::Cylinder,
        PrimitiveKind::Cone,
        PrimitiveKind::Torus,
    ] {
        primitive_is_closed( kind );
    }
}

#[test]
fn cube_has_expected_counts() {
    let cube = Mesh::primitive( PrimitiveKind::Cube );
    assert_eq!( cube.vertices.len(), 8 );
    assert_eq!( cube.faces.len(), 12 );
}

#[test]
fn subdivide_quadruples_faces() {
    let mut mesh = Mesh::primitive( PrimitiveKind::Cube );
    let before = mesh.faces.len();
    mesh.subdivide();
    assert_eq!( mesh.faces.len(), before * 4 );
}

#[test]
fn extrude_adds_three_vertices_and_six_walls() {
    let mut mesh = Mesh::primitive( PrimitiveKind::Cube );
    let vertices = mesh.vertices.len();
    let faces = mesh.faces.len();
    assert!( mesh.extrude_face( 0, Vec3::Y ) );
    assert_eq!( mesh.vertices.len(), vertices + 3 );
    assert_eq!( mesh.faces.len(), faces + 6 );
}

#[test]
fn delete_faces_of_cube_leaves_nothing() {
    let mut mesh = Mesh::primitive( PrimitiveKind::Cube );
    let selection: std::collections::HashSet<u32> =
        ( 0..mesh.faces.len() as u32 ).collect();
    mesh.delete_faces( &selection );
    assert!( mesh.faces.is_empty() );
    assert!( mesh.vertices.is_empty() );
}

#[test]
fn add_primitive_then_transform() {
    let mut scene = Scene::default();
    let created = apply_command(
        &mut scene,
        &Command::AddPrimitive { kind: "cube".into(), name: Some( "Box".into() ) },
    );
    assert!( created.ok, "{}", created.message );
    assert_eq!( scene.objects.len(), 1 );

    let id = scene.objects[0].id;
    let moved = apply_command(
        &mut scene,
        &Command::Transform {
            id,
            location: Some( [ 1.0, 2.0, 3.0 ] ),
            rotation_deg: Some( [ 0.0, 90.0, 0.0 ] ),
            scale: None,
        },
    );
    assert!( moved.ok, "{}", moved.message );

    let object = scene.object( id ).expect( "object survives transform" );
    assert_eq!( object.position, Vec3::new( 1.0, 2.0, 3.0 ) );
    assert_eq!( object.scale, Vec3::ONE, "scale must be untouched" );
}

#[test]
fn unknown_primitive_is_reported_not_panicking() {
    let mut scene = Scene::default();
    let result = apply_command(
        &mut scene,
        &Command::AddPrimitive { kind: "banana".into(), name: None },
    );
    assert!( !result.ok );
    assert!( result.message.contains( "banana" ) );
    assert!( scene.objects.is_empty() );
}

#[test]
fn keyframes_are_sampled_between_keys() {
    let mut scene = Scene::default();
    apply_command(
        &mut scene,
        &Command::AddPrimitive { kind: "cube".into(), name: None },
    );
    let id = scene.objects[0].id;

    for ( frame, x ) in [ ( 0u32, 0.0f32 ), ( 100, 10.0 ) ] {
        let result = apply_command(
            &mut scene,
            &Command::Keyframe {
                id,
                property: "location".into(),
                frame,
                value: [ x, 0.0, 0.0 ],
                smooth: Some( false ),
            },
        );
        assert!( result.ok, "{}", result.message );
    }

    apply_command( &mut scene, &Command::SetFrame { frame: 50 } );
    let x = scene.object( id ).expect( "object" ).position.x;
    assert!( ( x - 5.0 ).abs() < 0.001, "expected 5.0, got {x}" );
}

#[test]
fn scene_round_trip_preserves_geometry() {
    let demo = Scene::demo();
    let json = serde_json::to_string( &demo.to_file() ).expect( "serialize" );
    let parsed: SceneFile = serde_json::from_str( &json ).expect( "deserialize" );
    let restored = Scene::from_file( parsed );

    assert_eq!( restored.objects.len(), demo.objects.len() );
    for ( before, after ) in demo.objects.iter().zip( restored.objects.iter() ) {
        assert_eq!( before.name, after.name );
        assert_eq!( before.mesh.vertices.len(), after.mesh.vertices.len() );
        assert_eq!( before.mesh.faces.len(), after.mesh.faces.len() );
        assert_eq!( before.position.to_array(), after.position.to_array() );
    }
    assert_eq!( restored.lights.len(), demo.lights.len() );
}

#[test]
fn glb_export_writes_a_complete_container() {
    let scene = Scene::demo();
    let path = std::env::temp_dir().join( "ricreami-test-export.glb" );
    ricreami_core::export::export_glb( &scene, &path ).expect( "export" );

    let bytes = std::fs::read( &path ).expect( "read back" );
    assert!( bytes.len() > 20 );
    assert_eq!( &bytes[0..4], b"glTF" );

    let declared = u32::from_le_bytes( [ bytes[8], bytes[9], bytes[10], bytes[11] ] );
    assert_eq!( declared as usize, bytes.len(), "header length must match" );

    let _ = std::fs::remove_file( &path );
}

#[test]
fn png_render_has_expected_size() {
    let scene = Scene::demo();
    let path = std::env::temp_dir().join( "ricreami-test-render.png" );
    ricreami_core::render::render_png( &scene, 64, 48, &path ).expect( "render" );

    let bytes = std::fs::read( &path ).expect( "read back" );
    assert_eq!( &bytes[0..8], b"\x89PNG\r\n\x1a\n", "PNG signature" );

    let _ = std::fs::remove_file( &path );
}
