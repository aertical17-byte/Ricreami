use ricreami_core::{ apply_command, Command, Scene };
use serde_json::{ json, Value };
use std::io::{ self, BufRead, Write };
use std::path::PathBuf;

const PROTOCOL_VERSION: &str = "2025-06-18";

fn help_text() -> String {
    let mut s = String::from(
        "Ricreami MCP — comandi disponibili nel campo 'command' di ricreami_command.\n\
         Coordinate: X destra, Y su, Z profondità. Rotazioni in GRADI.\n\n"
    );
    let entries = [
        ( "add_primitive", "{kind: cube|sphere|plane|cylinder|cone|torus, name?}" ),
        ( "duplicate", "{id}" ),
        ( "delete_object", "{id}" ),
        ( "list_objects", "{}" ),
        ( "select", "{id}" ),
        ( "transform", "{id, location?:[x,y,z], rotation_deg?:[x,y,z], scale?:[x,y,z]}" ),
        ( "rename", "{id, name}" ),
        ( "set_material", "{id, color?:[r,g,b,a], metallic?:0..1, roughness?:0..1}" ),
        ( "add_light", "{name?, kind?:point|sun|area, position?, color?:[r,g,b], energy?}" ),
        ( "subdivide", "{id}" ),
        ( "extrude", "{id, face, offset:[x,y,z]}" ),
        ( "keyframe", "{id, property:location|rotation|scale, frame, value:[x,y,z], smooth?}" ),
        ( "remove_track", "{id, property}" ),
        ( "set_frame", "{frame}" ),
        ( "evaluate", "{frame}" ),
        ( "set_camera", "{target?, yaw_deg?, pitch_deg?, distance?}" ),
        ( "render", "{path, width?, height?}" ),
        ( "export_glb", "{path}" ),
        ( "export_obj", "{path}" ),
        ( "save", "{path}" ),
        ( "load", "{path}" ),
        ( "new_scene", "{}" ),
        ( "scene_json", "{}" ),
        ( "reset_demo", "{}" ),
    ];
    for (op, args) in entries {
        s.push_str( &format!( "- {}: {}\n", op, args ) );
    }
    s.push_str( "\nEsempio: {\"command\":{\"op\":\"add_primitive\",\"kind\":\"torus\"}}\n" );
    s
}

fn tools() -> Value {
    json!([
        {
            "name": "ricreami_command",
            "description": "Esegui un'operazione su Ricreami (modellazione, materiali, luci, camera, animazione, export). Tutte le modifiche vengono salvate nel file scena condiviso con l'app desktop.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "command": {
                        "type": "object",
                        "description": "Comando Ricreami. Deve contenere 'op'. Chiama ricreami_help per l'elenco.",
                        "properties": {
                            "op": { "type": "string" },
                            "id": { "type": "integer" },
                            "name": { "type": "string" },
                            "kind": { "type": "string" },
                            "location": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                            "rotation_deg": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                            "scale": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                            "color": { "type": "array", "items": { "type": "number" } },
                            "metallic": { "type": "number" },
                            "roughness": { "type": "number" },
                            "energy": { "type": "number" },
                            "position": { "type": "array", "items": { "type": "number" } },
                            "face": { "type": "integer" },
                            "offset": { "type": "array", "items": { "type": "number" } },
                            "property": { "type": "string" },
                            "frame": { "type": "integer" },
                            "value": { "type": "array", "items": { "type": "number" } },
                            "smooth": { "type": "boolean" },
                            "yaw_deg": { "type": "number" },
                            "pitch_deg": { "type": "number" },
                            "distance": { "type": "number" },
                            "target": { "type": "array", "items": { "type": "number" } },
                            "path": { "type": "string" },
                            "width": { "type": "integer" },
                            "height": { "type": "integer" }
                        },
                        "required": ["op"]
                    }
                },
                "required": ["command"]
            }
        },
        {
            "name": "ricreami_help",
            "description": "Elenca tutti i comandi Ricreami e il formato degli argomenti.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "ricreami_scene",
            "description": "Restituisce la scena Ricreami corrente come JSON (oggetti, mesh, materiali, luci, animazioni). Sola lettura.",
            "inputSchema": { "type": "object", "properties": {} }
        }
    ])
}

fn text_result(text: String, is_error: bool) -> Value {
    json!({
        "content": [{ "type": "text", "text": text }],
        "isError": is_error
    })
}

fn handle_request(request: &Value, scene: &mut Scene, scene_path: &PathBuf) -> Option<Value> {
    let id = request.get( "id" ).cloned();
    let method = request.get( "method" )?.as_str()?.to_string();
    if method.starts_with( "notifications/" ) {
        return None;
    }

    let result = match method.as_str() {
        "initialize" => json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": "ricreami", "version": "0.1.0" },
        }),
        "ping" => json!( {} ),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => {
            let params = request.get( "params" ).cloned().unwrap_or( Value::Null );
            let name = params.get( "name" ).and_then( |v| v.as_str() ).unwrap_or( "" );
            let arguments = params.get( "arguments" ).cloned().unwrap_or( json!( {}) );
            match name {
                "ricreami_help" => text_result( help_text(), false ),
                "ricreami_scene" => {
                    match serde_json::to_string_pretty( &scene.to_file() ) {
                        Ok( text ) => text_result( text, false ),
                        Err( e ) => text_result( e.to_string(), true ),
                    }
                }
                "ricreami_command" => {
                    let Some(command_value) = arguments.get( "command" ) else {
                        return Some( json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "error": { "code": -32602, "message": "campo 'command' mancante" }
                        }) );
                    };
                    let command: Command = match serde_json::from_value( command_value.clone() ) {
                        Ok( c ) => c,
                        Err( e ) => return Some( text_result( format!( "comando non valido: {}", e ), true ) ),
                    };
                    let persist = !matches!( command,
                        Command::ListObjects | Command::SceneJson | Command::NewScene
                    );
                    let response = apply_command( scene, &command );
                    if persist || matches!( command, Command::Save { .. } | Command::Load { .. } ) {
                        let _ = scene.save( scene_path );
                    }
                    let mut text = response.message.clone();
                    if let Some( data ) = response.data {
                        text.push_str( "\n" );
                        text.push_str( &serde_json::to_string_pretty( &data ).unwrap_or_default() );
                    }
                    text_result( text, !response.ok )
                }
                other => {
                    return Some( json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32601, "message": format!( "tool sconosciuto: {}", other ) }
                    }) );
                }
            }
        }
        other => {
            return Some( json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!( "metodo sconosciuto: {}", other ) }
            }) );
        }
    };
    Some( json!({ "jsonrpc": "2.0", "id": id, "result": result }) )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut scene_path = PathBuf::from( "scene.ric.json" );
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--scene" && i + 1 < args.len() {
            scene_path = PathBuf::from( &args[i + 1] );
            i += 2;
        } else {
            i += 1;
        }
    }

    let mut scene = Scene::load( &scene_path ).unwrap_or_else( |_| Scene::demo() );
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new( stdout.lock() );

    for line in stdin.lock().lines() {
        let Ok( line ) = line else { break; };
        if line.trim().is_empty() { continue; }
        let request: Value = match serde_json::from_str( &line ) {
            Ok( v ) => v,
            Err( e ) => {
                let _ = writeln!( out, "{}", json!({
                    "jsonrpc": "2.0", "id": null,
                    "error": { "code": -32700, "message": e.to_string() }
                }) );
                let _ = out.flush();
                continue;
            }
        };
        if let Some( response ) = handle_request( &request, &mut scene, &scene_path ) {
            let _ = writeln!( out, "{}", response );
            let _ = out.flush();
        }
    }
}
