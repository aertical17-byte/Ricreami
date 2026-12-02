use eframe::egui;
use egui::{ Color32, RichText, Vec2 };
use ricreami_core::animation::AnimProp;
use ricreami_core::commands::{ apply_command, Command };
use ricreami_core::math::{ euler_deg, EulerRot, Vec3 };
use ricreami_core::mesh::PrimitiveKind;
use ricreami_core::scene::Scene;
use std::path::PathBuf;

const BG: Color32 = Color32::from_rgb( 24, 24, 26 );
const PANEL: Color32 = Color32::from_rgb( 39, 39, 41 );
const PANEL_ALT: Color32 = Color32::from_rgb( 48, 48, 50 );
const TEXT: Color32 = Color32::from_rgb( 220, 220, 222 );
const TEXT_DIM: Color32 = Color32::from_rgb( 145, 145, 150 );
const ORANGE: Color32 = Color32::from_rgb( 247, 145, 34 );
const BLUE: Color32 = Color32::from_rgb( 58, 124, 180 );
const GREEN: Color32 = Color32::from_rgb( 105, 180, 110 );
const RED: Color32 = Color32::from_rgb( 200, 75, 70 );
const SELECT: Color32 = Color32::from_rgb( 110, 165, 230 );

const FULL_FRAME: u32 = 120;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Object,
    Edit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EditSelect {
    Vertex,
    Face,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Scene,
    Render,
    Animate,
    Mcp,
}

struct PendingRender;

pub struct RicreamiApp {
    scene: Scene,
    mode: Mode,
    edit_select: EditSelect,
    panel: Panel,
    selected_id: Option<u64>,
    scene_path: PathBuf,
    status: String,
    modified: bool,
    playing: bool,
    cmd_buffer: String,
    mcp_log: Vec<String>,
    viewport_texture: Option<egui::TextureHandle>,
    viewport_size: ( u32, u32 ),
    pending_render: Option<PendingRender>,
    show_shortcuts: bool,
}

impl RicreamiApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let scene_path = PathBuf::from( "scene.ric.json" );
        let scene = Scene::load( &scene_path ).unwrap_or_else( |_| Scene::demo() );
        Self {
            scene,
            mode: Mode::Object,
            edit_select: EditSelect::Vertex,
            panel: Panel::Scene,
            selected_id: None,
            scene_path,
            status: "Pronto. Trascina per orbitare, rotella per zoomare.".into(),
            modified: false,
            playing: false,
            cmd_buffer: String::new(),
            mcp_log: vec![
                "MCP integrato: gli agenti AI possono usare ricreami_command via stdio.".into(),
            ],
            viewport_texture: None,
            viewport_size: ( 800, 560 ),
            pending_render: None,
            show_shortcuts: false,
        }
    }

    fn run(&mut self, command: Command, note: &str) {
        let result = apply_command( &mut self.scene, &command );
        self.status = if result.ok {
            format!( "{} · {}", note, result.message )
        } else {
            result.message
        };
        if result.ok { self.modified = true; }
    }

    fn execute_command_json(&mut self, json: &str) {
        match serde_json::from_str::<Command>( json ) {
            Ok( cmd ) => {
                let label = format!( "{:?}", cmd );
                self.run( cmd, "MCP" );
                self.mcp_log.push( format!( "> {} → {}", label, self.status ) );
                if self.mcp_log.len() > 40 { self.mcp_log.remove( 0 ); }
            }
            Err( e ) => {
                self.status = format!( "Comando non valido: {}", e );
                self.mcp_log.push( self.status.clone() );
            }
        }
    }

    fn save(&mut self) {
        match self.scene.save( &self.scene_path ) {
            Ok( () ) => {
                self.status = format!( "Salvato: {}", self.scene_path.display() );
                self.modified = false;
            }
            Err( e ) => self.status = format!( "Errore salvataggio: {}", e ),
        }
    }

    fn open(&mut self) {
        match Scene::load( &self.scene_path ) {
            Ok( scene ) => {
                self.scene = scene;
                self.selected_id = None;
                self.status = "Scena caricata".into();
                self.modified = false;
            }
            Err( e ) => self.status = format!( "Errore apertura: {}", e ),
        }
    }

    fn export_glb(&mut self) {
        let path = PathBuf::from( "scene.glb" );
        match ricreami_core::export_glb( &self.scene, &path ) {
            Ok( () ) => self.status = "GLB esportato: scene.glb".into(),
            Err( e ) => self.status = format!( "Errore export: {}", e ),
        }
    }

    fn export_obj(&mut self) {
        let path = PathBuf::from( "scene.obj" );
        match ricreami_core::export_obj( &self.scene, &path ) {
            Ok( () ) => self.status = "OBJ esportato: scene.obj".into(),
            Err( e ) => self.status = format!( "Errore export: {}", e ),
        }
    }

    fn render_image(&mut self) {
        self.pending_render = Some( PendingRender );
        self.status = "Rendering in corso…".into();
    }

    fn color_image(&self) -> egui::ColorImage {
        let ( w, h ) = self.viewport_size;
        let rgba = ricreami_core::render_to_image( &self.scene, w, h );
        let mut pixels = Vec::with_capacity( rgba.len() / 3 );
        for px in rgba.chunks_exact( 3 ) {
            pixels.push( Color32::from_rgb( px[0], px[1], px[2] ) );
        }
        egui::ColorImage { size: [ w as usize, h as usize ], pixels }
    }

    fn render_texture(&mut self, ctx: &egui::Context) {
        if self.viewport_texture.is_none() {
            let image = self.color_image();
            self.viewport_texture = Some(
                ctx.load_texture( "viewport", image, egui::TextureOptions::NEAREST ),
            );
            return;
        }
        let image = self.color_image();
        if let Some( texture ) = self.viewport_texture.as_mut() {
            texture.set( image, egui::TextureOptions::NEAREST );
        }
    }

    fn handle_pending(&mut self, ctx: &egui::Context) {
        if self.pending_render.take().is_some() {
            let path = PathBuf::from( "render.png" );
            match ricreami_core::render_png( &self.scene, 1600, 1200, &path ) {
                Ok( () ) => self.status = "Render salvato: render.png".into(),
                Err( e ) => self.status = format!( "Errore render: {}", e ),
            }
        }
        if self.playing {
            let frame = ( self.scene.frame + 1 ) % ( FULL_FRAME + 1 );
            self.scene.frame = frame;
            ricreami_core::animation::evaluate( &mut self.scene, frame );
            ctx.request_repaint();
        }
    }

    fn draw_topbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal( |ui| {
            ui.strong( "RICREAMI" ).on_hover_text( "3D studio · motore Rust" );
            ui.label( RichText::new( format!( "v{}", ricreami_core::VERSION ) ).small().color( TEXT_DIM ) );
            ui.separator();
            ui.label( "File" );
            if ui.button( "Nuova" ).clicked() {
                self.run( Command::NewScene, "File" );
                self.selected_id = None;
            }
            if ui.button( "Apri" ).clicked() { self.open(); }
            if ui.button( "Salva" ).clicked() { self.save(); }
            ui.separator();
            if ui.button( "GLB" ).clicked() { self.export_glb(); }
            if ui.button( "OBJ" ).clicked() { self.export_obj(); }
            ui.separator();
            if ui.button( "Render PNG" ).clicked() { self.render_image(); }
            ui.separator();
            if ui.button( "?" ).clicked() { self.show_shortcuts = !self.show_shortcuts; }
            ui.with_layout( egui::Layout::right_to_left( egui::Align::Center ), |ui| {
                let label = if self.playing { "⏸ Pausa" } else { "▶ Play" };
                if ui.button( label ).clicked() { self.playing = !self.playing; }
                ui.label( format!( "Frame {}", self.scene.frame ) );
                let mut mcp = true;
                ui.checkbox( &mut mcp, "MCP" )
                    .on_hover_text( "Server MCP stdio attivo: ricreami-mcp" );
            } );
        } );
        ui.separator();
        ui.horizontal( |ui| {
            ui.selectable_value( &mut self.mode, Mode::Object, "Modalità Oggetto" );
            ui.selectable_value( &mut self.mode, Mode::Edit, "Modalità Modifica" );
            ui.separator();
            ui.label( "Seleziona" );
            ui.selectable_value( &mut self.edit_select, EditSelect::Vertex, "Vertici" );
            ui.selectable_value( &mut self.edit_select, EditSelect::Face, "Facce" );
            ui.separator();
            ui.label( "Aggiungi" );
            ui.selectable_value( &mut self.panel, Panel::Scene, "Scena" );
            ui.selectable_value( &mut self.panel, Panel::Render, "Render" );
            ui.selectable_value( &mut self.panel, Panel::Animate, "Animazione" );
            ui.selectable_value( &mut self.panel, Panel::Mcp, "MCP / AI" );
        } );
        let _ = ctx;
    }

    fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped( |ui| {
            ui.label( "Primitive:" );
            for ( name, kind ) in [
                ( "Cubo", PrimitiveKind::Cube ),
                ( "Sfera", PrimitiveKind::Sphere ),
                ( "Piano", PrimitiveKind::Plane ),
                ( "Cilindro", PrimitiveKind::Cylinder ),
                ( "Cono", PrimitiveKind::Cone ),
                ( "Toro", PrimitiveKind::Torus ),
            ] {
                if ui.button( name ).clicked() {
                    self.run(
                        Command::AddPrimitive { kind: kind.as_str().into(), name: None },
                        "Aggiunto",
                    );
                    self.selected_id = self.scene.objects.last().map( |o| o.id );
                }
            }
            ui.separator();
            let selected = self.selected_id;
            if ui.button( "Duplica" ).clicked() {
                if let Some( id ) = selected {
                    self.run( Command::Duplicate { id }, "Duplicato" );
                    self.selected_id = self.scene.objects.last().map( |o| o.id );
                }
            }
            if ui.button( "Elimina" ).clicked() {
                if let Some( id ) = selected {
                    self.run( Command::DeleteObject { id }, "Eliminato" );
                    self.selected_id = None;
                }
            }
            ui.separator();
            let mode = self.mode;
            if mode == Mode::Edit {
                if ui.button( "Suddividi" ).clicked() {
                    if let Some( id ) = selected {
                        self.run( Command::Subdivide { id }, "Mesh" );
                    }
                }
            }
        } );
    }

    fn draw_viewport(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let available = ui.available_size();
        let w = ( available.x - 16.0 ).max( 240.0 );
        let h = ( available.y - 16.0 ).max( 200.0 );
        let target_size = ( w as u32, h as u32 );
        if target_size != self.viewport_size {
            self.viewport_size = target_size;
            self.viewport_texture = None;
        }
        self.render_texture( ctx );

        let ( rect, response ) = ui.allocate_exact_size(
            Vec2::new( w, h ), egui::Sense::click_and_drag(),
        );
        if let Some( texture ) = &self.viewport_texture {
            let uv = egui::Rect::from_min_max( egui::pos2( 0.0, 0.0 ), egui::pos2( 1.0, 1.0 ) );
            ui.painter().image( texture.id(), rect, uv, Color32::WHITE );
        }
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same( 4 ),
            egui::Stroke::new( 1.0, PANEL_ALT ),
            egui::StrokeKind::Inside,
        );

        if response.dragged_by( egui::PointerButton::Primary ) {
            let delta = response.drag_delta();
            self.scene.camera.yaw -= delta.x * 0.008;
            self.scene.camera.pitch = ( self.scene.camera.pitch + delta.y * 0.008 )
                .clamp( -1.5, 1.5 );
        }
        if response.hovered() {
            let zoom = ctx.input( |i| i.raw_scroll_delta.y );
            if zoom != 0.0 {
                self.scene.camera.distance = ( self.scene.camera.distance * ( 1.0 - zoom * 0.001 ) )
                    .clamp( 1.0, 100.0 );
            }
        }

        let projected = ricreami_core::render::project_scene( &self.scene, w as u32, h as u32 );
        let mut clicked: Option<u64> = None;
        if response.clicked() {
            if let Some( pos ) = response.interact_pointer_pos() {
                let local = pos - rect.min;
                let px = local.x as i32;
                let py = local.y as i32;
                'outer: for object in &self.scene.objects {
                    if !object.visible { continue; }
                    let matrix = self.scene.matrix_for( object );
                    for face in &object.mesh.faces {
                        let screen: Vec<[i32; 2]> = face.iter()
                            .map( |&i| {
                                let world = ricreami_core::math::transform_point(
                                    matrix, object.mesh.vertices[i as usize],
                                );
                                ricreami_core::render::project_point(
                                    &self.scene, world, w as u32, h as u32,
                                )
                            } )
                            .collect();
                        if point_in_poly( px, py, &screen ) {
                            clicked = Some( object.id );
                            break 'outer;
                        }
                    }
                }
            }
        }
        if let Some( id ) = clicked {
            self.selected_id = Some( id );
            self.status = format!(
                "Selezionato: {}",
                self.scene.object( id ).map( |o| o.name.as_str() ).unwrap_or( "?" )
            );
        }

        let selected_id = self.selected_id;
        if self.mode == Mode::Edit {
            if let Some( id ) = selected_id {
                if let Some( object ) = self.scene.object( id ) {
                    let matrix = self.scene.matrix_for( object );
                    for ( i, vertex ) in object.mesh.vertices.iter().enumerate() {
                        if object.selected_vertices.contains( &( i as u32 ) ) {
                            let world = ricreami_core::math::transform_point( matrix, *vertex );
                            let p = ricreami_core::render::project_point(
                                &self.scene, world, w as u32, h as u32,
                            );
                            ui.painter().circle_filled(
                                rect.min + Vec2::new( p[0] as f32, p[1] as f32 ),
                                5.0, ORANGE,
                            );
                        }
                    }
                }
            }
        }
        for proj in &projected {
            if Some( proj.id ) != selected_id { continue; }
            for poly in &proj.polygons {
                let points: Vec<egui::Pos2> = poly.iter()
                    .map( |p| egui::pos2(
                        rect.min.x + p[0] as f32,
                        rect.min.y + p[1] as f32,
                    ) )
                    .collect();
                ui.painter().add( egui::Shape::closed_line(
                    points, egui::Stroke::new( 2.0_f32, SELECT ),
                ) );
            }
        }

        let objects = self.scene.objects.len();
        let vertices: usize = self.scene.objects.iter().map( |o| o.mesh.vertices.len() ).sum();
        let yaw = self.scene.camera.yaw.to_degrees();
        let pitch = self.scene.camera.pitch.to_degrees();
        let distance = self.scene.camera.distance;
        ui.painter().text(
            rect.min + Vec2::new( 12.0, 12.0 ), egui::Align2::LEFT_TOP,
            format!(
                "{} oggetti · {} vertici · camera {:.1}° / {:.1}° · dist {:.1}",
                objects, vertices, yaw, pitch, distance
            ),
            egui::FontId::proportional( 13.0 ), TEXT,
        );
    }

    fn draw_scene_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading( "Collezione" );
        ui.label( RichText::new( "Scene Collection" ).color( TEXT ) );
        ui.separator();
        let mut to_delete = None;
        egui::ScrollArea::vertical().max_height( 220.0 ).show( ui, |ui| {
            for object in &self.scene.objects {
                let selected = Some( object.id ) == self.selected_id;
                let label = format!( "{}  {}", if object.visible { "◉" } else { "◌" }, object.name );
                if ui.selectable_label( selected, label ).clicked() {
                    self.selected_id = Some( object.id );
                }
                if ui.button( RichText::new( "×" ).color( RED ).small() ).clicked() {
                    to_delete = Some( object.id );
                }
            }
        } );
        if let Some( id ) = to_delete {
            self.run( Command::DeleteObject { id }, "Eliminato" );
            if self.selected_id == Some( id ) { self.selected_id = None; }
        }

        ui.separator();
        ui.heading( "Proprietà" );
        let mode = self.mode;
        let mut queued: Vec<(Command, String)> = Vec::new();
        let mut local_changed = false;

        if let Some( id ) = self.selected_id {
            if self.scene.object( id ).is_some() {
                if let Some( object ) = self.scene.object_mut( id ) {
                    ui.horizontal( |ui| {
                        ui.label( "Nome" );
                        ui.text_edit_singleline( &mut object.name );
                    } );
                    let mut loc = object.position.to_array();
                    let e = object.rotation.to_euler( EulerRot::XYZ );
                    let mut rot = [
                        e.0.to_degrees(), e.1.to_degrees(), e.2.to_degrees(),
                    ];
                    let mut scale = object.scale.to_array();

                    vec3_ui( ui, "Posizione", &mut loc, 0.01 );
                    vec3_ui( ui, "Rotazione °", &mut rot, 1.0 );
                    vec3_ui( ui, "Scala", &mut scale, 0.01 );

                    if loc != object.position.to_array() {
                        object.position = Vec3::new( loc[0], loc[1], loc[2] );
                        local_changed = true;
                    }
                    let rot_rad = [
                        rot[0].to_radians(), rot[1].to_radians(), rot[2].to_radians(),
                    ];
                    let current = object.rotation.to_euler( EulerRot::XYZ );
                    if rot_rad != [ current.0, current.1, current.2 ] {
                        object.rotation = euler_deg( rot[0], rot[1], rot[2] );
                        local_changed = true;
                    }
                    if scale != object.scale.to_array() {
                        object.scale = Vec3::new( scale[0], scale[1], scale[2] );
                        local_changed = true;
                    }

                    ui.separator();
                    ui.heading( "Materiale" );
                    let mut color = object.material.base_color;
                    ui.color_edit_button_rgba_unmultiplied( &mut color );
                    ui.label( format!(
                        "RGBA: {:.2}, {:.2}, {:.2}, {:.2}",
                        color[0], color[1], color[2], color[3]
                    ) );
                    if color != object.material.base_color {
                        object.material.base_color = color;
                        local_changed = true;
                    }
                    if ui.add( egui::Slider::new(
                        &mut object.material.metallic, 0.0..=1.0,
                    ).text( "Metallico" ) ).dragged() { local_changed = true; }
                    if ui.add( egui::Slider::new(
                        &mut object.material.roughness, 0.0..=1.0,
                    ).text( "Ruvidezza" ) ).dragged() { local_changed = true; }

                    ui.separator();
                    let name = object.name.clone();
                    let vertices = object.mesh.vertices.len();
                    let faces = object.mesh.faces.len();
                    ui.label( format!( "Mesh '{}': {} vertici, {} facce", name, vertices, faces ) );
                    if mode == Mode::Edit {
                        ui.horizontal( |ui| {
                            if ui.button( "Suddividi" ).clicked() {
                                queued.push( ( Command::Subdivide { id }, "Mesh".into() ) );
                            }
                            if ui.button( "Estrudi faccia 0" ).clicked() {
                                queued.push( (
                                    Command::Extrude {
                                        id, face: 0, offset: [ 0.0, 0.3, 0.0 ],
                                    },
                                    "Estrusione".into(),
                                ) );
                            }
                            if ui.button( "Pulisci selezione" ).clicked() {
                                object.selected_vertices.clear();
                                object.selected_faces.clear();
                            }
                        } );
                    }
                }
            }
        } else {
            ui.label( RichText::new( "Nessun oggetto selezionato" ).color( TEXT_DIM ) );
            ui.label( RichText::new(
                "Aggiungi una primitiva dalla barra degli strumenti."
            ).small().color( TEXT_DIM ) );
        }
        for ( cmd, note ) in queued { self.run( cmd, &note ); }
        if local_changed { self.modified = true; }

        ui.separator();
        ui.heading( "Luci" );
        for light in &self.scene.lights {
            ui.label( format!( "{} · {:?} · energia {:.1}", light.name, light.kind, light.energy ) );
        }
        if ui.button( "+ Luce puntuale" ).clicked() {
            self.run(
                Command::AddLight {
                    name: None, kind: Some( "point".into() ),
                    position: None, color: None, energy: None,
                },
                "Luce",
            );
        }
    }

    fn draw_render_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading( "Render" );
        ui.label( "Renderer CPU in Rust: veloce, deterministico, senza GPU." );
        ui.separator();
        if ui.button( "Render PNG 1600×1200" ).clicked() { self.render_image(); }
        if ui.button( "Esporta GLB" ).clicked() { self.export_glb(); }
        if ui.button( "Esporta OBJ" ).clicked() { self.export_obj(); }
        ui.separator();
        ui.heading( "Camera" );
        let mut yaw = self.scene.camera.yaw.to_degrees();
        let mut pitch = self.scene.camera.pitch.to_degrees();
        let mut distance = self.scene.camera.distance;
        if ui.add( egui::Slider::new( &mut yaw, -180.0..=180.0 ).text( "Yaw °" ) ).dragged()
            || ui.add( egui::Slider::new( &mut pitch, -89.0..=89.0 ).text( "Pitch °" ) ).dragged()
            || ui.add( egui::Slider::new( &mut distance, 1.0..=50.0 ).text( "Distanza" ) ).dragged()
        {
            self.scene.camera.yaw = yaw.to_radians();
            self.scene.camera.pitch = pitch.to_radians();
            self.scene.camera.distance = distance;
        }
        ui.separator();
        ui.heading( "Ambiente" );
        ui.label( "Luce ambientale 0.35 · sole direzionale 0.65" );
        ui.label( "Materiali PBR: baseColor, metallico, ruvidezza" );
    }

    fn draw_animate_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading( "Animazione" );
        let frame = self.scene.frame;
        ui.label( format!( "Frame {} / {} · {} fps", frame, FULL_FRAME, self.scene.fps ) );
        ui.horizontal( |ui| {
            if ui.button( "◀◀" ).clicked() {
                self.scene.frame = 0;
                ricreami_core::animation::evaluate( &mut self.scene, 0 );
            }
            if ui.button( "◀" ).clicked() {
                let target = self.scene.frame.saturating_sub( 1 );
                self.scene.frame = target;
                ricreami_core::animation::evaluate( &mut self.scene, target );
            }
            let label = if self.playing { "⏸" } else { "▶" };
            if ui.button( label ).clicked() { self.playing = !self.playing; }
            if ui.button( "▶▶" ).clicked() {
                self.scene.frame = FULL_FRAME;
                ricreami_core::animation::evaluate( &mut self.scene, FULL_FRAME );
            }
            ui.checkbox( &mut self.playing, "Loop" );
        } );
        if ui.add( egui::Slider::new( &mut self.scene.frame, 0..=FULL_FRAME ).text( "Frame" ) ).dragged() {
            let target = self.scene.frame;
            ricreami_core::animation::evaluate( &mut self.scene, target );
        }

        ui.separator();
        ui.heading( "Keyframe" );
        let id = self.selected_id;
        let ( name, loc, rot, scale ) = match id.and_then( |i| self.scene.object( i ) ) {
            Some( object ) => {
                let e = object.rotation.to_euler( EulerRot::XYZ );
                (
                    object.name.clone(),
                    object.position.to_array(),
                    [ e.0.to_degrees(), e.1.to_degrees(), e.2.to_degrees() ],
                    object.scale.to_array(),
                )
            }
            None => {
                ui.label( "Seleziona un oggetto per aggiungere keyframe." );
                return;
            }
        };
        ui.label( format!( "Oggetto: {}", name ) );

        let mut queued: Vec<(Command, String)> = Vec::new();
        for prop in [ AnimProp::Location, AnimProp::Rotation, AnimProp::Scale ] {
            let value = match prop {
                AnimProp::Location => loc,
                AnimProp::Rotation => rot,
                AnimProp::Scale => scale,
            };
            ui.horizontal( |ui| {
                ui.label( prop.as_str() );
                ui.label( format!( "[{:.1}, {:.1}, {:.1}]", value[0], value[1], value[2] ) );
                if ui.button( "Inserisci keyframe" ).clicked() {
                    queued.push( (
                        Command::Keyframe {
                            id: id.unwrap(),
                            property: prop.as_str().into(),
                            frame: self.scene.frame,
                            value,
                            smooth: Some( true ),
                        },
                        "Keyframe".into(),
                    ) );
                }
            } );
        }
        ui.separator();
        ui.heading( "Tracce" );
        let mut remove: Option<( u64, AnimProp )> = None;
        for track in &self.scene.tracks {
            if Some( track.object_id ) != id { continue; }
            ui.horizontal( |ui| {
                ui.label( format!( "{}, {} chiavi", track.property.as_str(), track.keys.len() ) );
                if ui.button( "×" ).clicked() {
                    remove = Some( ( track.object_id, track.property ) );
                }
            } );
        }
        if let Some( ( id, prop ) ) = remove {
            queued.push( (
                Command::RemoveTrack { id, property: prop.as_str().into() },
                "Traccia rimossa".into(),
            ) );
        }
        for ( cmd, note ) in queued.drain( .. ) { self.run( cmd, &note ); }
    }

    fn draw_mcp_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading( "MCP / Agenti AI" );
        ui.label( "Server MCP stdio incluso: esegue gli stessi comandi della GUI." );
        ui.code( "ricreami-mcp --scene scene.ric.json" );
        ui.separator();
        ui.label( "Tools esposti:" );
        ui.monospace( "ricreami_command · ricreami_scene · ricreami_help" );
        ui.separator();
        ui.heading( "Prompt rapido" );
        ui.label( "Incolla un comando JSON per testarlo come farebbe un agente:" );
        ui.text_edit_multiline( &mut self.cmd_buffer );
        if ui.button( "Esegui comando" ).clicked() {
            let json = self.cmd_buffer.clone();
            self.execute_command_json( &json );
        }
        if ui.button( "Mostra scena JSON" ).clicked() {
            self.execute_command_json( "{\"op\":\"scene_json\"}" );
        }
        ui.separator();
        ui.heading( "Esempi" );
        for example in [
            "{\"op\":\"add_primitive\",\"kind\":\"torus\"}",
            "{\"op\":\"set_material\",\"id\":1,\"color\":[0.2,0.6,1,1]}",
            "{\"op\":\"keyframe\",\"id\":1,\"property\":\"rotation\",\"frame\":0,\"value\":[0,0,0]}",
            "{\"op\":\"render\",\"path\":\"render.png\",\"width\":800,\"height\":600}",
        ] {
            if ui.button( example ).clicked() { self.cmd_buffer = example.into(); }
        }
        ui.separator();
        ui.heading( "Log" );
        egui::ScrollArea::vertical().max_height( 220.0 ).show( ui, |ui| {
            for line in &self.mcp_log { ui.monospace( line ); }
        } );
    }

    fn draw_shortcuts(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts { return; }
        egui::Window::new( "Scorciatoie e guida" )
            .collapsible( false )
            .resizable( false )
            .open( &mut self.show_shortcuts )
            .show( ctx, |ui| {
                ui.label( "Drag sinistro: orbita camera" );
                ui.label( "Rotella: zoom" );
                ui.label( "Click: seleziona oggetto" );
                ui.label( "Modalità Modifica: vertici/facce, suddividi, estrudi" );
                ui.label( "Animazione: keyframe e Play" );
                ui.label( "MCP: gli stessi comandi da un agente AI" );
                ui.separator();
                ui.label( "Salvataggio: File > Salva (scene.ric.json)" );
            } );
    }
}

fn vec3_ui(ui: &mut egui::Ui, label: &str, value: &mut [f32; 3], speed: f32) {
    ui.horizontal( |ui| {
        ui.label( label );
        for ( i, v ) in value.iter_mut().enumerate() {
            let prefix = match i { 0 => "X ", 1 => "Y ", _ => "Z " };
            ui.add(
                egui::DragValue::new( v )
                    .speed( speed )
                    .prefix( prefix )
                    .max_decimals( 2 ),
            );
        }
    } );
}

fn point_in_poly(x: i32, y: i32, poly: &[[i32; 2]]) -> bool {
    if poly.len() < 3 { return false; }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let ( xi, yi ) = ( poly[i][0], poly[i][1] );
        let ( xj, yj ) = ( poly[j][0], poly[j][1] );
        if ( yi > y ) != ( yj > y ) && x < ( xj - xi ) * ( y - yi ) / ( yj - yi ) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

impl eframe::App for RicreamiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_pending( ctx );

        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = PANEL;
        visuals.panel_fill = PANEL;
        visuals.extreme_bg_color = PANEL_ALT;
        visuals.override_text_color = Some( TEXT );
        visuals.selection.bg_fill = Color32::from_rgb( 60, 90, 130 );
        visuals.selection.stroke = egui::Stroke::new( 1.0_f32, TEXT );
        ctx.set_visuals( visuals );

        egui::TopBottomPanel::top( "top" ).show( ctx, |ui| {
            ui.add_space( 4.0 );
            self.draw_topbar( ui, ctx );
            ui.add_space( 4.0 );
        } );

        egui::TopBottomPanel::top( "tools" ).show( ctx, |ui| {
            ui.add_space( 4.0 );
            self.draw_toolbar( ui );
            ui.add_space( 4.0 );
        } );

        egui::TopBottomPanel::bottom( "status" ).show( ctx, |ui| {
            ui.horizontal( |ui| {
                ui.label( RichText::new( self.status.as_str() ).color( TEXT ) );
                ui.with_layout( egui::Layout::right_to_left( egui::Align::Center ), |ui| {
                    if self.modified {
                        ui.colored_label( ORANGE, "● modifiche non salvate" );
                    } else {
                        ui.colored_label( GREEN, "● salvato" );
                    }
                } );
            } );
        } );

        egui::SidePanel::right( "properties" )
            .default_width( 330.0 )
            .min_width( 250.0 )
            .show( ctx, |ui| {
                ui.add_space( 6.0 );
                egui::ScrollArea::vertical().show( ui, |ui| {
                    match self.panel {
                        Panel::Scene => self.draw_scene_panel( ui ),
                        Panel::Render => self.draw_render_panel( ui ),
                        Panel::Animate => self.draw_animate_panel( ui ),
                        Panel::Mcp => self.draw_mcp_panel( ui ),
                    }
                } );
            } );

        egui::CentralPanel::default()
            .frame( egui::Frame::default().fill( BG ).inner_margin( egui::Margin::same( 8 ) ) )
            .show( ctx, |ui| {
                self.draw_viewport( ui, ctx );
            } );

        self.draw_shortcuts( ctx );
    }
}
