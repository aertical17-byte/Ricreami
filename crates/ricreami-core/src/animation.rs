use crate::math::{ euler_deg, Vec3 };
use crate::scene::Scene;
use serde::{ Deserialize, Serialize };

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Easing {
    Linear,
    Smooth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimProp {
    Location,
    Rotation,
    Scale,
}

impl AnimProp {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "location" | "position" | "loc" => Some( Self::Location ),
            "rotation" | "rotate" | "rot" => Some( Self::Rotation ),
            "scale" => Some( Self::Scale ),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Location => "location",
            Self::Rotation => "rotation",
            Self::Scale => "scale",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Keyframe {
    pub frame: u32,
    pub value: [f32; 3],
    pub easing: Easing,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Track {
    pub object_id: u64,
    pub property: AnimProp,
    pub keys: Vec<Keyframe>,
}

impl Track {
    pub fn sample(&self, frame: u32) -> Option<[f32; 3]> {
        if self.keys.is_empty() { return None; }
        let mut keys: Vec<&Keyframe> = self.keys.iter().collect();
        keys.sort_by_key( |k| k.frame );
        if frame <= keys[0].frame { return Some( keys[0].value ); }
        if frame >= keys[keys.len() - 1].frame { return Some( keys[keys.len() - 1].value ); }
        for pair in keys.windows( 2 ) {
            let ( a, b ) = ( pair[0], pair[1] );
            if frame >= a.frame && frame <= b.frame {
                let span = ( b.frame - a.frame ) as f32;
                let mut t = ( frame - a.frame ) as f32 / span;
                if a.easing == Easing::Smooth {
                    t = t * t * ( 3.0 - 2.0 * t );
                }
                let mut out = [ 0.0f32; 3 ];
                for i in 0..3 {
                    out[i] = a.value[i] + ( b.value[i] - a.value[i] ) * t;
                }
                return Some( out );
            }
        }
        None
    }
}

/// Applica tutte le tracce all'frame richiesto.
pub fn evaluate(scene: &mut Scene, frame: u32) {
    let tracks = scene.tracks.clone();
    for track in &tracks {
        let Some(value) = track.sample( frame ) else { continue; };
        if let Some( object ) = scene.object_mut( track.object_id ) {
            match track.property {
                AnimProp::Location => {
                    object.position = Vec3::new( value[0], value[1], value[2] );
                }
                AnimProp::Rotation => {
                    // I valori sono gradi, come mostrati nella UI.
                    object.rotation = euler_deg( value[0], value[1], value[2] );
                }
                AnimProp::Scale => {
                    object.scale = Vec3::new( value[0], value[1], value[2] );
                }
            }
        }
    }
}
