use crate::scene::Scene;
use std::path::Path;

fn f32_bytes(v: f32) -> [u8; 4] { v.to_le_bytes() }

/// Export GLB binario (glTF 2.0): mesh, materiali baseColor e nodi con TRS.
pub fn export_glb(scene: &Scene, path: &Path) -> Result<(), String> {
    let mut json = serde_json::json!({
        "asset": { "version": "2.0", "generator": "Ricreami" },
        "scene": 0,
        "scenes": [{ "nodes": [] }],
        "nodes": [],
        "meshes": [],
        "materials": [],
        "accessors": [],
        "bufferViews": [],
        "buffers": [{}],
    });

    let mut binary: Vec<u8> = Vec::new();
    let mut buffer_views = Vec::new();
    let mut accessors = Vec::new();
    let mut meshes = Vec::new();
    let mut materials = Vec::new();
    let mut nodes = Vec::new();
    let mut scene_nodes = Vec::new();

    for object in scene.objects.iter().filter( |o| !o.mesh.vertices.is_empty() ) {
        let mesh_index = meshes.len();
        if object.mesh.vertices.is_empty() { continue; }

        let mut pos = Vec::new();
        for v in &object.mesh.vertices {
            pos.extend_from_slice( &f32_bytes( v.x ) );
            pos.extend_from_slice( &f32_bytes( v.y ) );
            pos.extend_from_slice( &f32_bytes( v.z ) );
        }
        while binary.len() % 4 != 0 { binary.push( 0 ); }
        let pos_offset = binary.len() as u32;
        let pos_len = pos.len() as u32;
        binary.extend_from_slice( &pos );
        let pos_view = buffer_views.len() as u32;
        buffer_views.push( serde_json::json!({
            "buffer": 0, "byteOffset": pos_offset, "byteLength": pos_len, "target": 34962,
        }) );
        let pos_accessor = accessors.len() as u32;
        accessors.push( serde_json::json!({
            "bufferView": pos_view, "componentType": 5126,
            "count": object.mesh.vertices.len(),
            "type": "VEC3", "min": [-1.0, -1.0, -1.0], "max": [1.0, 1.0, 1.0],
        }) );

        let mut idx = Vec::new();
        for face in &object.mesh.faces {
            for &i in face {
                idx.extend_from_slice( &( i as u16 ).to_le_bytes() );
            }
        }
        while binary.len() % 4 != 0 { binary.push( 0 ); }
        let idx_offset = binary.len() as u32;
        let idx_len = idx.len() as u32;
        binary.extend_from_slice( &idx );
        let idx_view = buffer_views.len() as u32;
        buffer_views.push( serde_json::json!({
            "buffer": 0, "byteOffset": idx_offset, "byteLength": idx_len, "target": 34963,
        }) );
        let idx_accessor = accessors.len() as u32;
        accessors.push( serde_json::json!({
            "bufferView": idx_view, "componentType": 5123,
            "count": object.mesh.faces.len() * 3, "type": "SCALAR",
        }) );

        let mat = object.material.base_color;
        materials.push( serde_json::json!({
            "name": format!( "{}_material", object.name ),
            "pbrMetallicRoughness": {
                "baseColorFactor": mat,
                "metallicFactor": object.material.metallic,
                "roughnessFactor": object.material.roughness,
            },
            "doubleSided": true,
        }) );
        let material_index = materials.len() - 1;

        meshes.push( serde_json::json!({
            "name": format!( "{}_mesh", object.name ),
            "primitives": [{
                "attributes": { "POSITION": pos_accessor },
                "indices": idx_accessor,
                "material": material_index,
                "mode": 4,
            }],
        }) );

        let q = object.rotation;
        nodes.push( serde_json::json!({
            "name": object.name,
            "mesh": mesh_index,
            "translation": object.position.to_array(),
            "rotation": [q.x, q.y, q.z, q.w],
            "scale": object.scale.to_array(),
        }) );
        scene_nodes.push( nodes.len() - 1 );
    }

    while binary.len() % 4 != 0 { binary.push( 0 ); }
    json[ "scenes" ][0][ "nodes" ] = serde_json::json!( scene_nodes );
    json[ "nodes" ] = serde_json::json!( nodes );
    json[ "meshes" ] = serde_json::json!( meshes );
    json[ "materials" ] = serde_json::json!( materials );
    json[ "accessors" ] = serde_json::json!( accessors );
    json[ "bufferViews" ] = serde_json::json!( buffer_views );
    json[ "buffers" ][0][ "byteLength" ] = serde_json::json!( binary.len() );

    let mut json_text = serde_json::to_string( &json ).map_err( |e| e.to_string() )?.into_bytes();
    while json_text.len() % 4 != 0 { json_text.push( b' ' ); }

    let total = 12 + 8 + json_text.len() + 8 + binary.len();
    let mut out = Vec::with_capacity( total );
    out.extend_from_slice( b"glTF" );
    out.extend_from_slice( &2u32.to_le_bytes() );
    out.extend_from_slice( &( total as u32 ).to_le_bytes() );
    out.extend_from_slice( &( json_text.len() as u32 ).to_le_bytes() );
    out.extend_from_slice( b"JSON" );
    out.extend_from_slice( &json_text );
    out.extend_from_slice( &( binary.len() as u32 ).to_le_bytes() );
    out.extend_from_slice( b"BIN\0" );
    out.extend_from_slice( &binary );
    std::fs::write( path, out ).map_err( |e| e.to_string() )
}

pub fn export_obj(scene: &Scene, path: &Path) -> Result<(), String> {
    let mut text = String::from( "# Ricreami OBJ export\n" );
    let mut base = 1u32;
    for object in &scene.objects {
        if object.mesh.vertices.is_empty() { continue; }
        text.push_str( &format!( "o {}\n", object.name ) );
        for v in &object.mesh.vertices {
            text.push_str( &format!( "v {} {} {}\n", v.x, v.y, v.z ) );
        }
        for face in &object.mesh.faces {
            text.push_str( &format!(
                "f {} {} {}\n",
                face[0] + base, face[1] + base, face[2] + base
            ) );
        }
        base += object.mesh.vertices.len() as u32;
    }
    std::fs::write( path, text ).map_err( |e| e.to_string() )
}
