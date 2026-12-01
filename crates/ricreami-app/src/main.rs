mod app;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size( [ 1500.0, 900.0 ] )
            .with_min_inner_size( [ 900.0, 600.0 ] )
            .with_title( "Ricreami — 3D studio" ),
        ..Default::default()
    };
    eframe::run_native(
        "Ricreami",
        options,
        Box::new( |cc| {
            let app = Box::new( app::RicreamiApp::new( cc ) ) as Box<dyn eframe::App>;
            Ok::<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>>( app )
        } ),
    )
}
