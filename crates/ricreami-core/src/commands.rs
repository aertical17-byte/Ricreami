use crate::animation::{ AnimProp, Easing, Keyframe, Track };
use crate::math::{ euler_deg, Vec3 };
use crate::mesh::PrimitiveKind;
use crate::scene::{ Light, LightKind, Material, Scene };
use serde::{ Deserialize, Serialize };
use std::path::PathBuf;

/// Tutte le operazioni eseguibili sia dalla UI sia da un agente AI via MCP.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    AddPrimitive { kind: String, name: Option<String> },
    Duplicate { id: u64 },
    DeleteObject { id: u64 },
    ListObjects,
    Select { id: u64 },
    Transform {
        id: u64,
        location: Option<[f32; 3]>,
        rotation_deg: Option<[f32; 3]>,
        scale: Option<[f32; 3]>,
    },
    Rename { id: u64, name: String },
    SetMaterial {
        id: u64,
        color: Option<[f32; 4]>,
        metallic: Option<f32>,
        roughness: Option<f32>,
    },
    AddLight {
        name: Option<String>,
        kind: Option<String>,
        position: Option<[f32; 3]>,
        color: Option<[f32; 3]>,
        energy: Option<f32>,
    },
    Subdivide { id: u64 },
    Extrude { id: u64, face: u32, offset: [f32; 3] },
    Keyframe { id: u64, property: String, frame: u32, value: [f32; 3], smooth: Option<bool> },
    RemoveTrack { id: u64, property: String },
    SetFrame { frame: u32 },
    Evaluate { frame: u32 },
    SetCamera {
        target: Option<[f32; 3]>,
        yaw_deg: Option<f32>,
        pitch_deg: Option<f32>,
        distance: Option<f32>,
    },
    Render { path: String, width: Option<u32>, height: Option<u32> },
    ExportGlb { path: String },
    ExportObj { path: String },
    Save { path: String },
    Load { path: String },
    NewScene,
    SceneJson,
    ResetDemo,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CommandResult {
    pub ok: bool,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

impl CommandResult {
    pub fn ok(message: impl Into<String>) -> Self {
        Self { ok: true, message: message.into(), data: None }
    }

    pub fn with_data(message: impl Into<String>, data: serde_json::Value) -> Self {
        Self { ok: true, message: message.into(), data: Some( data ) }
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), data: None }
    }
}

fn parse_light_kind(s: Option<&str>) -> Result<LightKind, String> {
    match s.unwrap_or( "point" ).trim().to_ascii_lowercase().as_str() {
        "point" => Ok( LightKind::Point ),
        "sun" => Ok( LightKind::Sun ),
        "area" => Ok( LightKind::Area ),
        other => Err( format!( "luce sconosciuta: {}", other ) ),
    }
}

fn rotation_degrees(object: &crate::scene::Object) -> [f32; 3] {
    let e = object.rotation.to_euler( crate::math::EulerRot::XYZ );
    [ e.0.to_degrees(), e.1.to_degrees(), e.2.to_degrees() ]
}

fn scene_summary(scene: &Scene) -> serde_json::Value {
    let objects: Vec<serde_json::Value> = scene.objects.iter().map( |o| serde_json::json!({
        "id": o.id,
        "name": o.name,
        "location": o.position.to_array(),
        "rotation_deg": rotation_degrees( o ),
        "scale": o.scale.to_array(),
        "vertices": o.mesh.vertices.len(),
        "faces": o.mesh.faces.len(),
        "color": o.material.base_color,
    }) ).collect();

    serde_json::json!({
        "frame": scene.frame,
        "fps": scene.fps,
        "object_count": scene.objects.len(),
        "light_count": scene.lights.len(),
        "track_count": scene.tracks.len(),
        "objects": objects,
        "camera": {
            "target": scene.camera.target.to_array(),
            "distance": scene.camera.distance,
            "yaw_deg": scene.camera.yaw.to_degrees(),
            "pitch_deg": scene.camera.pitch.to_degrees(),
        },
    })
}

/// Applica un comando alla scena. Non fa I/O di rete.
pub fn apply_command(scene: &mut Scene, cmd: &Command) -> CommandResult {
    match cmd {
        Command::AddPrimitive { kind, name } => {
            let Some(primitive) = PrimitiveKind::parse( kind ) else {
                let options = PrimitiveKind::ALL.join( ", " );
                return CommandResult::err( format!( "primitive '{}' non valida. Scegli: {}", kind, options ) );
            };
            let label = name.clone().unwrap_or_else( || {
                let raw = primitive.as_str();
                let mut chars = raw.chars();
                let capitalized = match chars.next() {
                    Some( first ) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => "Object".to_string(),
                };
                let mut unique = capitalized.clone();
                let mut i = 2;
                while scene.find_by_name( &unique ).is_some() {
                    unique = format!( "{} {}", capitalized, i );
                    i += 1;
                }
                unique
            } );
            let obj = scene.add_primitive( primitive, &label );
            CommandResult::with_data(
                format!( "creato '{}' (id {})", obj.name, obj.id ),
                serde_json::json!({ "id": obj.id, "name": obj.name }),
            )
        }
        Command::Duplicate { id } => {
            let Some(source) = scene.object( *id ) else {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            };
            let mut object = source.clone();
            object.id = scene.next_id;
            scene.next_id += 1;
            object.name = format!( "{} copy", object.name );
            object.position += Vec3::new( 0.5, 0.0, 0.5 );
            let new_id = object.id;
            let name = object.name.clone();
            scene.objects.push( object );
            CommandResult::with_data(
                format!( "duplicato come '{}'", name ),
                serde_json::json!({ "id": new_id, "name": name }),
            )
        }
        Command::DeleteObject { id } => {
            if scene.remove_object( *id ) {
                CommandResult::ok( format!( "oggetto {} eliminato", id ) )
            } else {
                CommandResult::err( format!( "oggetto {} non trovato", id ) )
            }
        }
        Command::ListObjects => CommandResult::with_data(
            format!( "{} oggetti, {} luci", scene.objects.len(), scene.lights.len() ),
            scene_summary( scene ),
        ),
        Command::Select { id } => {
            if scene.object( *id ).is_none() {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            }
            let mut summary = scene_summary( scene );
            summary[ "selected_id" ] = serde_json::json!( id );
            CommandResult::with_data( format!( "selezionato {}", id ), summary )
        }
        Command::Transform { id, location, rotation_deg, scale } => {
            let Some(object) = scene.object_mut( *id ) else {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            };
            if let Some(v) = location {
                object.position = Vec3::new( v[0], v[1], v[2] );
            }
            if let Some(v) = rotation_deg { object.rotation = euler_deg( v[0], v[1], v[2] ); }
            if let Some(v) = scale {
                object.scale = Vec3::new( v[0], v[1], v[2] );
            }
            CommandResult::ok( format!( "trasformato '{}'", object.name ) )
        }
        Command::Rename { id, name } => {
            let Some(object) = scene.object_mut( *id ) else {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            };
            object.name = name.clone();
            CommandResult::ok( format!( "rinominato in '{}'", name ) )
        }
        Command::SetMaterial { id, color, metallic, roughness } => {
            let Some(object) = scene.object_mut( *id ) else {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            };
            if let Some(c) = color { object.material.base_color = *c; }
            if let Some(v) = metallic { object.material.metallic = v.clamp( 0.0, 1.0 ); }
            if let Some(v) = roughness { object.material.roughness = v.clamp( 0.0, 1.0 ); }
            CommandResult::ok( format!( "materiale aggiornato: '{}'", object.name ) )
        }
        Command::AddLight { name, kind, position, color, energy } => {
            let parsed = match parse_light_kind( kind.as_deref() ) {
                Ok( k ) => k,
                Err( e ) => return CommandResult::err( e ),
            };
            let label = name.clone().unwrap_or_else( || format!( "Light {}", scene.lights.len() + 1 ) );
            let light = Light {
                name: label.clone(),
                kind: parsed,
                position: position.map( Vec3::from ).unwrap_or( Vec3::new( 3.0, 5.0, 3.0 ) ),
                color: color.unwrap_or( [ 1.0, 1.0, 1.0 ] ),
                energy: energy.unwrap_or( 1.0 ),
            };
            scene.lights.push( light );
            CommandResult::ok( format!( "luce '{}' aggiunta", label ) )
        }
        Command::Subdivide { id } => {
            let Some(object) = scene.object_mut( *id ) else {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            };
            object.mesh.subdivide();
            CommandResult::ok( format!( "suddiviso '{}': {} facce", object.name, object.mesh.faces.len() ) )
        }
        Command::Extrude { id, face, offset } => {
            let Some(object) = scene.object_mut( *id ) else {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            };
            if object.mesh.extrude_face(
                *face as usize,
                Vec3::new( offset[0], offset[1], offset[2] ),
            ) {
                CommandResult::ok( format!( "faccia {} estrusa su '{}'", face, object.name ) )
            } else {
                CommandResult::err( format!( "faccia {} non esiste ({} facce)", face, object.mesh.faces.len() ) )
            }
        }
        Command::Keyframe { id, property, frame, value, smooth } => {
            let Some(prop) = AnimProp::parse( property ) else {
                return CommandResult::err( format!( "proprietà '{}' non valida (location, rotation, scale)", property ) );
            };
            if scene.object( *id ).is_none() {
                return CommandResult::err( format!( "oggetto {} non trovato", id ) );
            }
            let key = Keyframe {
                frame: *frame,
                value: *value,
                easing: if smooth.unwrap_or( true ) { Easing::Smooth } else { Easing::Linear },
            };
            if let Some(track) = scene.tracks.iter_mut()
                .find( |t| t.object_id == *id && t.property == prop ) {
                track.keys.retain( |k| k.frame != *frame );
                track.keys.push( key );
            } else {
                scene.tracks.push( Track { object_id: *id, property: prop, keys: vec![ key ] } );
            }
            CommandResult::ok( format!( "keyframe {} @{} su {}", prop.as_str(), frame, id ) )
        }
        Command::RemoveTrack { id, property } => {
            let Some(prop) = AnimProp::parse( property ) else {
                return CommandResult::err( format!( "proprietà '{}' non valida", property ) );
            };
            let before = scene.tracks.len();
            scene.tracks.retain( |t| !( t.object_id == *id && t.property == prop ) );
            if scene.tracks.len() < before {
                CommandResult::ok( format!( "traccia {} rimossa", prop.as_str() ) )
            } else {
                CommandResult::err( "traccia non trovata".into() )
            }
        }
        Command::SetFrame { frame } => {
            scene.frame = *frame;
            crate::animation::evaluate( scene, *frame );
            CommandResult::ok( format!( "frame {}", frame ) )
        }
        Command::Evaluate { frame } => {
            scene.frame = *frame;
            crate::animation::evaluate( scene, *frame );
            CommandResult::ok( format!( "animazione valutata al frame {}", frame ) )
        }
        Command::SetCamera { target, yaw_deg, pitch_deg, distance } => {
            if let Some(v) = target {
                scene.camera.target = Vec3::new( v[0], v[1], v[2] );
            }
            if let Some(v) = yaw_deg { scene.camera.yaw = v.to_radians(); }
            if let Some(v) = pitch_deg {
                scene.camera.pitch = v.clamp( -89.0, 89.0 ).to_radians();
            }
            if let Some(v) = distance { scene.camera.distance = v.clamp( 0.5, 500.0 ); }
            CommandResult::ok( "camera aggiornata" )
        }
        Command::Render { path, width, height } => {
            let w = width.unwrap_or( 800 ).clamp( 64, 4096 );
            let h = height.unwrap_or( 600 ).clamp( 64, 4096 );
            match crate::render::render_png( scene, w, h, &PathBuf::from( path ) ) {
                Ok( () ) => CommandResult::ok( format!( "render PNG salvato: {}", path ) ),
                Err( e ) => CommandResult::err( e ),
            }
        }
        Command::ExportGlb { path } => {
            match crate::export::export_glb( scene, &PathBuf::from( path ) ) {
                Ok( () ) => CommandResult::ok( format!( "GLB esportato: {}", path ) ),
                Err( e ) => CommandResult::err( e ),
            }
        }
        Command::ExportObj { path } => {
            match crate::export::export_obj( scene, &PathBuf::from( path ) ) {
                Ok( () ) => CommandResult::ok( format!( "OBJ esportato: {}", path ) ),
                Err( e ) => CommandResult::err( e ),
            }
        }
        Command::Save { path } => {
            match scene.save( &PathBuf::from( path ) ) {
                Ok( () ) => CommandResult::ok( format!( "scena salvata: {}", path ) ),
                Err( e ) => CommandResult::err( e ),
            }
        }
        Command::Load { path } => {
            match Scene::load( &PathBuf::from( path ) ) {
                Ok( loaded ) => {
                    *scene = loaded;
                    CommandResult::ok( format!( "scena caricata: {}", path ) )
                }
                Err( e ) => CommandResult::err( e ),
            }
        }
        Command::NewScene => {
            *scene = Scene::default();
            CommandResult::ok( "nuova scena vuota" )
        }
        Command::SceneJson => {
            match serde_json::to_value( scene.to_file() ) {
                Ok( value ) => CommandResult::with_data( "scena serializzata", value ),
                Err( e ) => CommandResult::err( e.to_string() ),
            }
        }
        Command::ResetDemo => {
            *scene = Scene::demo();
            CommandResult::ok( "scena demo ripristinata" )
        }
    }
}
