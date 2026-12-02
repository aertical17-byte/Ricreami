use crate::animation::Track;
use crate::math::{ trs, Mat4, Quat, Vec3 };
use crate::mesh::{ Mesh, PrimitiveKind };
use serde::{ Deserialize, Serialize };
use std::collections::HashSet;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightKind {
    Point,
    Sun,
    Area,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Material {
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self { base_color: [ 0.78, 0.78, 0.8, 1.0 ], metallic: 0.0, roughness: 0.55 }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub id: u64,
    pub name: String,
    pub mesh: Mesh,
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    pub material: Material,
    pub visible: bool,
    pub selected_vertices: HashSet<u32>,
    pub selected_faces: HashSet<u32>,
}

#[derive(Clone, Debug)]
pub struct Light {
    pub name: String,
    pub kind: LightKind,
    pub position: Vec3,
    pub color: [f32; 3],
    pub energy: f32,
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            yaw: 0.7,
            pitch: 0.45,
            distance: 8.0,
            fov_y: 50.0f32.to_radians(),
            near: 0.01,
            far: 1000.0,
        }
    }
}

impl Camera {
    pub fn eye(&self) -> Vec3 {
        let cp = self.pitch.cos();
        self.target + Vec3::new(
            cp * self.yaw.sin(),
            self.pitch.sin(),
            cp * self.yaw.cos(),
        ) * self.distance
    }
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub lights: Vec<Light>,
    pub tracks: Vec<Track>,
    pub camera: Camera,
    pub frame: u32,
    pub fps: u32,
    pub next_id: u64,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
            tracks: Vec::new(),
            camera: Camera::default(),
            frame: 0,
            fps: 24,
            next_id: 1,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectDto {
    pub id: u64,
    pub name: String,
    pub vertices: Vec<[f32; 3]>,
    pub faces: Vec<[u32; 3]>,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
    pub material: Material,
    pub visible: bool,
    pub selected_vertices: Vec<u32>,
    pub selected_faces: Vec<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LightDto {
    pub name: String,
    pub kind: LightKind,
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub energy: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CameraDto {
    pub target: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub fov_y: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneFile {
    pub version: u32,
    pub objects: Vec<ObjectDto>,
    pub lights: Vec<LightDto>,
    pub tracks: Vec<Track>,
    pub camera: CameraDto,
    pub frame: u32,
    pub fps: u32,
}

impl Scene {
    pub fn demo() -> Self {
        let mut scene = Self::default();
        scene.add_primitive( PrimitiveKind::Plane, "Ground" ).scale = Vec3::splat( 4.0 );
        scene.add_primitive( PrimitiveKind::Cube, "Cube" ).position = Vec3::new( 0.0, 0.5, 0.0 );
        let ball = scene.add_primitive( PrimitiveKind::Sphere, "Sphere" );
        ball.position = Vec3::new( 2.0, 0.5, 0.0 );
        ball.material.base_color = [ 0.9, 0.4, 0.15, 1.0 ];
        scene.lights.push( Light {
            name: "Sun".into(), kind: LightKind::Sun,
            position: Vec3::new( 3.0, 6.0, 4.0 ), color: [ 1.0, 0.96, 0.9 ], energy: 1.5,
        } );
        scene.lights.push( Light {
            name: "Point".into(), kind: LightKind::Point,
            position: Vec3::new( -3.0, 2.0, -2.0 ), color: [ 0.35, 0.6, 1.0 ], energy: 12.0,
        } );
        scene
    }

    pub fn add_primitive(&mut self, kind: PrimitiveKind, name: &str) -> &mut Object {
        let id = self.next_id;
        self.next_id += 1;
        self.objects.push( Object {
            id,
            name: name.to_string(),
            mesh: Mesh::primitive( kind ),
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            material: Material::default(),
            visible: true,
            selected_vertices: HashSet::new(),
            selected_faces: HashSet::new(),
        } );
        self.objects.last_mut().unwrap()
    }

    pub fn remove_object(&mut self, id: u64) -> bool {
        if let Some( i ) = self.object_index( id ) {
            self.objects.remove( i );
            self.tracks.retain( |t| t.object_id != id );
            true
        } else {
            false
        }
    }

    pub fn object_index(&self, id: u64) -> Option<usize> {
        self.objects.iter().position( |o| o.id == id )
    }

    pub fn object(&self, id: u64) -> Option<&Object> {
        self.object_index( id ).map( |i| &self.objects[i] )
    }

    pub fn object_mut(&mut self, id: u64) -> Option<&mut Object> {
        let i = self.object_index( id )?;
        Some( &mut self.objects[i] )
    }

    pub fn find_by_name(&self, name: &str) -> Option<&Object> {
        self.objects.iter().find( |o| o.name == name )
    }

    pub fn find_by_name_mut(&mut self, name: &str) -> Option<&mut Object> {
        self.objects.iter_mut().find( |o| o.name == name )
    }

    pub fn matrix_for(&self, object: &Object) -> Mat4 {
        trs( object.position, object.rotation, object.scale )
    }

    pub fn to_file(&self) -> SceneFile {
        SceneFile {
            version: 1,
            objects: self.objects.iter().map( |o| ObjectDto {
                id: o.id,
                name: o.name.clone(),
                vertices: o.mesh.vertices.iter().map( |v| v.to_array() ).collect(),
                faces: o.mesh.faces.clone(),
                position: o.position.to_array(),
                rotation: o.rotation.to_array(),
                scale: o.scale.to_array(),
                material: o.material.clone(),
                visible: o.visible,
                selected_vertices: o.selected_vertices.iter().copied().collect(),
                selected_faces: o.selected_faces.iter().copied().collect(),
            } ).collect(),
            lights: self.lights.iter().map( |l| LightDto {
                name: l.name.clone(),
                kind: l.kind,
                position: l.position.to_array(),
                color: l.color,
                energy: l.energy,
            } ).collect(),
            tracks: self.tracks.clone(),
            camera: CameraDto {
                target: self.camera.target.to_array(),
                yaw: self.camera.yaw,
                pitch: self.camera.pitch,
                distance: self.camera.distance,
                fov_y: self.camera.fov_y,
            },
            frame: self.frame,
            fps: self.fps,
        }
    }

    pub fn from_file(file: SceneFile) -> Self {
        let mut objects: Vec<Object> = Vec::with_capacity( file.objects.len() );
        for o in file.objects {
            let vertices: Vec<Vec3> = o
                .vertices
                .iter()
                .map( |v| Vec3::new( v[0], v[1], v[2] ) )
                .collect();
            let selected_vertices: HashSet<u32> = o.selected_vertices.into_iter().collect();
            let selected_faces: HashSet<u32> = o.selected_faces.into_iter().collect();
            objects.push( Object {
                id: o.id,
                name: o.name,
                mesh: Mesh::from_vertices_faces( vertices, o.faces ),
                position: Vec3::new( o.position[0], o.position[1], o.position[2] ),
                rotation: Quat::from_array( o.rotation ),
                scale: Vec3::new( o.scale[0], o.scale[1], o.scale[2] ),
                material: o.material,
                visible: o.visible,
                selected_vertices,
                selected_faces,
            } );
        }
        let lights = file.lights.into_iter().map( |l| Light {
            name: l.name,
            kind: l.kind,
            position: Vec3::new( l.position[0], l.position[1], l.position[2] ),
            color: l.color,
            energy: l.energy,
        } ).collect();
        let next_id = objects.iter().map( |o| o.id + 1 ).max().unwrap_or( 1 );
        Self {
            objects,
            lights,
            tracks: file.tracks,
            camera: Camera {
                target: Vec3::new(
                    file.camera.target[0], file.camera.target[1], file.camera.target[2],
                ),
                yaw: file.camera.yaw,
                pitch: file.camera.pitch,
                distance: file.camera.distance,
                fov_y: file.camera.fov_y,
                near: 0.01,
                far: 1000.0,
            },
            frame: file.frame,
            fps: file.fps,
            next_id,
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty( &self.to_file() ).map_err( |e| e.to_string() )?;
        std::fs::write( path, text ).map_err( |e| e.to_string() )
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string( path ).map_err( |e| e.to_string() )?;
        let file: SceneFile = serde_json::from_str( &text ).map_err( |e| e.to_string() )?;
        Ok( Self::from_file( file ) )
    }
}
