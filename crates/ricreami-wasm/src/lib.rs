use ricreami_core::{ apply_command, Command, Scene };
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Ricreami {
    scene: Scene,
}

#[wasm_bindgen]
impl Ricreami {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Ricreami {
        Ricreami { scene: Scene::demo() }
    }

    #[wasm_bindgen(js_name = newScene)]
    pub fn new_scene( &mut self ) {
        self.scene = Scene::default();
    }

    #[wasm_bindgen(js_name = loadDemo)]
    pub fn load_demo( &mut self ) {
        self.scene = Scene::demo();
    }

    /// Esegue un comando JSON e restituisce il risultato come JSON.
    pub fn command( &mut self, command_json: &str ) -> String {
        let result = match serde_json::from_str::<Command>( command_json ) {
            Ok( command ) => apply_command( &mut self.scene, &command ),
            Err( e ) => ricreami_core::CommandResult::err( format!( "comando non valido: {}", e ) ),
        };
        serde_json::to_string( &result ).unwrap_or_else( |_| "{\"ok\":false}".into() )
    }

    /// Restituisce la scena come JSON.
    #[wasm_bindgen(js_name = sceneJson)]
    pub fn scene_json( &self ) -> String {
        serde_json::to_string( &self.scene.to_file() ).unwrap_or_else( |_| "{}".into() )
    }

    /// Carica una scena da JSON.
    #[wasm_bindgen(js_name = setSceneJson)]
    pub fn set_scene_json( &mut self, json: &str ) -> String {
        match serde_json::from_str::<ricreami_core::SceneFile>( json ) {
            Ok( file ) => {
                self.scene = Scene::from_file( file );
                "{\"ok\":true}".into()
            }
            Err( e ) => format!( "{{\"ok\":false,\"message\":{:?}}}", e.to_string() ),
        }
    }

    /// Render RGBA8 come bytes (width * height * 4).
    pub fn render( &self, width: u32, height: u32 ) -> Vec<u8> {
        let rgb = ricreami_core::render_to_image( &self.scene, width, height );
        let mut rgba = Vec::with_capacity( rgb.len() / 3 * 4 );
        for pixel in rgb.chunks_exact( 3 ) {
            rgba.extend_from_slice( &[ pixel[0], pixel[1], pixel[2], 255 ] );
        }
        rgba
    }

    /// Proietta un oggetto in coordinate schermo (per picking/hit testing).
    #[wasm_bindgen(js_name = projectScene)]
    pub fn project_scene( &self, width: u32, height: u32 ) -> String {
        let projected = ricreami_core::project_scene( &self.scene, width, height );
        serde_json::to_string( &projected ).unwrap_or_else( |_| "[]".into() )
    }
}

#[wasm_bindgen]
pub fn version() -> String {
    ricreami_core::VERSION.into()
}
