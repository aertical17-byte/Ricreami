use crate::math::{ Mat4, Vec3 };
use std::collections::{ HashMap, HashSet };

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveKind {
    Cube,
    Sphere,
    Plane,
    Cylinder,
    Cone,
    Torus,
}

impl PrimitiveKind {
    pub const ALL: [&'static str; 6] = [ "cube", "sphere", "plane", "cylinder", "cone", "torus" ];

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cube" | "box" => Some( Self::Cube ),
            "sphere" | "uvsphere" | "ball" => Some( Self::Sphere ),
            "plane" | "ground" => Some( Self::Plane ),
            "cylinder" | "tube" => Some( Self::Cylinder ),
            "cone" => Some( Self::Cone ),
            "torus" | "donut" => Some( Self::Torus ),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cube => "cube",
            Self::Sphere => "sphere",
            Self::Plane => "plane",
            Self::Cylinder => "cylinder",
            Self::Cone => "cone",
            Self::Torus => "torus",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
}

fn mid(cache: &HashMap<(u32, u32), u32>, a: u32, b: u32) -> u32 {
    let key = if a < b { ( a, b ) } else { ( b, a ) };
    cache[&key]
}

impl Mesh {
    pub fn empty() -> Self {
        Self { vertices: Vec::new(), faces: Vec::new() }
    }

    pub fn from_vertices_faces(vertices: Vec<Vec3>, faces: Vec<[u32; 3]>) -> Self {
        Self { vertices, faces }
    }

    pub fn primitive(kind: PrimitiveKind) -> Self {
        match kind {
            PrimitiveKind::Cube => Self::cube(),
            PrimitiveKind::Sphere => Self::sphere(),
            PrimitiveKind::Plane => Self::plane(),
            PrimitiveKind::Cylinder => Self::cylinder(),
            PrimitiveKind::Cone => Self::cone(),
            PrimitiveKind::Torus => Self::torus(),
        }
    }

    fn cube() -> Self {
        let s = 0.5;
        let vertices = vec![
            Vec3::new(-s, -s, -s), Vec3::new(s, -s, -s), Vec3::new(s, s, -s), Vec3::new(-s, s, -s),
            Vec3::new(-s, -s, s), Vec3::new(s, -s, s), Vec3::new(s, s, s), Vec3::new(-s, s, s),
        ];
        let faces = vec![
            [4, 5, 6], [4, 6, 7],
            [1, 0, 3], [1, 3, 2],
            [5, 1, 2], [5, 2, 6],
            [0, 4, 7], [0, 7, 3],
            [7, 6, 2], [7, 2, 3],
            [0, 1, 5], [0, 5, 4],
        ];
        Self { vertices, faces }
    }

    fn plane() -> Self {
        let n = 4u32;
        let row = n + 1;
        let mut vertices = Vec::new();
        for z in 0..=n {
            for x in 0..=n {
                vertices.push( Vec3::new(
                    x as f32 / n as f32 * 2.0 - 1.0,
                    0.0,
                    z as f32 / n as f32 * 2.0 - 1.0,
                ) );
            }
        }
        let mut faces = Vec::new();
        for z in 0..n {
            for x in 0..n {
                let a = z * row + x;
                let b = a + 1;
                let c = a + row;
                let d = c + 1;
                faces.push( [a, c, b] );
                faces.push( [b, c, d] );
            }
        }
        Self { vertices, faces }
    }

    fn sphere() -> Self {
        let seg = 24u32;
        let rings = 16u32;
        let row = seg + 1;
        let mut vertices = Vec::new();
        for y in 0..=rings {
            let phi = y as f32 / rings as f32 * PI;
            for x in 0..=seg {
                let theta = x as f32 / seg as f32 * TAU;
                vertices.push( Vec3::new(
                    theta.sin() * phi.sin(),
                    phi.cos(),
                    theta.cos() * phi.sin(),
                ) * 0.5 );
            }
        }
        let mut faces = Vec::new();
        for y in 0..rings {
            for x in 0..seg {
                let a = y * row + x;
                let b = a + 1;
                let c = a + row;
                let d = c + 1;
                faces.push( [a, c, b] );
                faces.push( [b, c, d] );
            }
        }
        Self { vertices, faces }
    }

    fn cylinder() -> Self {
        let seg = 24u32;
        let mut vertices = Vec::new();
        for i in 0..seg {
            let a = i as f32 / seg as f32 * TAU;
            vertices.push( Vec3::new( a.cos() * 0.5, -0.5, a.sin() * 0.5 ) );
        }
        for i in 0..seg {
            let a = i as f32 / seg as f32 * TAU;
            vertices.push( Vec3::new( a.cos() * 0.5, 0.5, a.sin() * 0.5 ) );
        }
        let mut faces = Vec::new();
        for i in 0..seg {
            let n = ( i + 1 ) % seg;
            faces.push( [i, n, seg + i] );
            faces.push( [n, seg + n, seg + i] );
            faces.push( [0, seg + n, seg + i] );
            faces.push( [seg, i, n] );
        }
        Self { vertices, faces }
    }

    fn cone() -> Self {
        let seg = 24u32;
        let mut vertices = Vec::new();
        for i in 0..seg {
            let a = i as f32 / seg as f32 * TAU;
            vertices.push( Vec3::new( a.cos() * 0.5, -0.5, a.sin() * 0.5 ) );
        }
        let apex = vertices.len() as u32;
        vertices.push( Vec3::new( 0.0, 0.5, 0.0 ) );
        let mut faces = Vec::new();
        for i in 0..seg {
            let n = ( i + 1 ) % seg;
            faces.push( [i, n, apex] );
            faces.push( [apex, n, 0] );
        }
        Self { vertices, faces }
    }

    fn torus() -> Self {
        let major = 32u32;
        let minor = 12u32;
        let r1 = 0.6f32;
        let r2 = 0.25f32;
        let row = minor + 1;
        let mut vertices = Vec::new();
        for i in 0..=major {
            let u = i as f32 / major as f32 * TAU;
            for j in 0..=minor {
                let v = j as f32 / minor as f32 * TAU;
                vertices.push( Vec3::new(
                    ( r1 + r2 * v.cos() ) * u.cos(),
                    r2 * v.sin(),
                    ( r1 + r2 * v.cos() ) * u.sin(),
                ) );
            }
        }
        let mut faces = Vec::new();
        for i in 0..major {
            for j in 0..minor {
                let a = i * row + j;
                let b = a + 1;
                let c = a + row;
                let d = c + 1;
                faces.push( [a, c, b] );
                faces.push( [b, c, d] );
            }
        }
        Self { vertices, faces }
    }

    pub fn apply_matrix(&mut self, matrix: Mat4) {
        for v in &mut self.vertices {
            *v = crate::math::transform_point( matrix, *v );
        }
    }

    pub fn face_normals(&self) -> Vec<Vec3> {
        self.faces.iter().map( |f| {
            let a = self.vertices[f[0] as usize];
            let b = self.vertices[f[1] as usize];
            let c = self.vertices[f[2] as usize];
            let n = ( b - a ).cross( c - a );
            if n.length_squared() < 1e-12 { Vec3::Y } else { n.normalize() }
        } ).collect()
    }

    pub fn vertex_normals(&self) -> Vec<Vec3> {
        let mut out = vec![ Vec3::ZERO; self.vertices.len() ];
        for (face, normal) in self.faces.iter().zip( self.face_normals() ) {
            for &i in face {
                out[i as usize] += normal;
            }
        }
        for n in &mut out {
            if n.length_squared() < 1e-12 { *n = Vec3::Y; } else { *n = n.normalize(); }
        }
        out
    }

    pub fn move_vertices(&mut self, selection: &HashSet<u32>, delta: Vec3) {
        for (i, v) in self.vertices.iter_mut().enumerate() {
            if selection.contains( &( i as u32 ) ) {
                *v += delta;
            }
        }
    }

    /// Elimina le facce selezionate e restituisce la mappa vecchio indice -> nuovo indice.
    pub fn delete_faces(&mut self, selection: &HashSet<u32>) -> Vec<u32> {
        let mut keep = vec![ false; self.vertices.len() ];
        for (fi, face) in self.faces.iter().enumerate() {
            if !selection.contains( &( fi as u32 ) ) {
                for &i in face { keep[i as usize] = true; }
            }
        }
        let mut map = vec![ u32::MAX; self.vertices.len() ];
        let mut new_vertices = Vec::new();
        for (i, &k) in keep.iter().enumerate() {
            if k {
                map[i] = new_vertices.len() as u32;
                new_vertices.push( self.vertices[i] );
            }
        }
        let mut new_faces = Vec::new();
        for (fi, face) in self.faces.iter().enumerate() {
            if !selection.contains( &( fi as u32 ) ) {
                new_faces.push( [ map[face[0] as usize], map[face[1] as usize], map[face[2] as usize] ] );
            }
        }
        self.vertices = new_vertices;
        self.faces = new_faces;
        map
    }

    /// Suddivide ogni triangolo in quattro.
    pub fn subdivide(&mut self) {
        let mut cache: HashMap<(u32, u32), u32> = HashMap::new();
        let mut extra = Vec::new();
        for face in &self.faces {
            for (a, b) in [ ( face[0], face[1] ), ( face[1], face[2] ), ( face[2], face[0] ) ] {
                let key = if a < b { ( a, b ) } else { ( b, a ) };
                if !cache.contains_key( &key ) {
                    let p = ( self.vertices[a as usize] + self.vertices[b as usize] ) * 0.5;
                    let idx = ( self.vertices.len() + extra.len() ) as u32;
                    extra.push( p );
                    cache.insert( key, idx );
                }
            }
        }
        self.vertices.extend( extra );
        let mut new_faces = Vec::with_capacity( self.faces.len() * 4 );
        for face in &self.faces {
            let m01 = mid( &cache, face[0], face[1] );
            let m12 = mid( &cache, face[1], face[2] );
            let m20 = mid( &cache, face[2], face[0] );
            new_faces.push( [face[0], m01, m20] );
            new_faces.push( [m01, face[1], m12] );
            new_faces.push( [m20, m12, face[2]] );
            new_faces.push( [m01, m12, m20] );
        }
        self.faces = new_faces;
    }

    /// Estrude una faccia: sposta la faccia e crea le pareti laterali.
    pub fn extrude_face(&mut self, face_index: usize, offset: Vec3) -> bool {
        if face_index >= self.faces.len() { return false; }
        let face = self.faces[face_index];
        let base = self.vertices.len() as u32;
        for &i in &face {
            let p = self.vertices[i as usize];
            self.vertices.push( p + offset );
        }
        let ( a, b, c ) = ( face[0], face[1], face[2] );
        let ( na, nb, nc ) = ( base, base + 1, base + 2 );
        self.faces.push( [a, b, nb] );
        self.faces.push( [a, nb, na] );
        self.faces.push( [b, c, nc] );
        self.faces.push( [b, nc, nb] );
        self.faces.push( [c, a, na] );
        self.faces.push( [c, na, nc] );
        self.faces[face_index] = [na, nb, nc];
        true
    }
}
