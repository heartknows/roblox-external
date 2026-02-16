pub mod vectors {
    use crate::globals::read_storage;
    use crate::sdk::classes::VisualEngine;
    use crate::sdk::math::matrixes::Matrix3;
    use std::ops::{Add, Div, Mul, Sub};

    pub trait Vector {
        fn dot(&self, other: &Self) -> f32;
        fn magnitude(&self) -> f32;
        fn normalize(&self) -> Self;
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default, Debug)]
    pub struct Vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    impl Add for Vector3 {
        type Output = Vector3;

        fn add(self, other: Vector3) -> Vector3 {
            Vector3 {
                x: self.x + other.x,
                y: self.y + other.y,
                z: self.z + other.z,
            }
        }
    }
    impl Sub for Vector3 {
        type Output = Vector3;

        fn sub(self, other: Vector3) -> Vector3 {
            Vector3 {
                x: self.x - other.x,
                y: self.y - other.y,
                z: self.z - other.z,
            }
        }
    }
    impl Mul<f32> for Vector3 {
        type Output = Vector3;

        fn mul(self, scalar: f32) -> Vector3 {
            Vector3 {
                x: self.x * scalar,
                y: self.y * scalar,
                z: self.z * scalar,
            }
        }
    }
    impl Div<f32> for Vector3 {
        type Output = Vector3;

        fn div(self, scalar: f32) -> Vector3 {
            Vector3 {
                x: self.x / scalar,
                y: self.y / scalar,
                z: self.z / scalar,
            }
        }
    }
    impl Vector for Vector3 {
        fn dot(&self, other: &Self) -> f32 {
            self.x * other.x + self.y * other.y + self.z * other.z
        }
        fn magnitude(&self) -> f32 {
            f32::sqrt(self.x * self.x + self.y * self.y + self.z * self.z)
        }
        fn normalize(&self) -> Self {
            let mag = self.magnitude();
            const EPS: f32 = 1e-6;
            if mag <= EPS {
                return Self {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                };
            }
            Self {
                x: self.x / mag,
                y: self.y / mag,
                z: self.z / mag,
            }
        }
    }
    impl Vector3 {
        pub fn cross(&self, other: &Self) -> Self {
            Self {
                x: self.y * other.z - self.z * other.y,
                y: self.z * other.x - self.x * other.z,
                z: self.x * other.y - self.y * other.x,
            }
        }

        pub fn to_screen(&self) -> Option<Vector2> {
            let s = read_storage();

            let dimensions = s.visualengine.get_dimensions()?;
            let view_mtx = s.visualengine.get_view_matrix()?;

            let quat_x = (self.x * view_mtx.m[0])
                + (self.y * view_mtx.m[1])
                + (self.z * view_mtx.m[2])
                + view_mtx.m[3];
            let quat_y = (self.x * view_mtx.m[4])
                + (self.y * view_mtx.m[5])
                + (self.z * view_mtx.m[6])
                + view_mtx.m[7];
            let quat_w = (self.x * view_mtx.m[12])
                + (self.y * view_mtx.m[13])
                + (self.z * view_mtx.m[14])
                + view_mtx.m[15];

            if quat_w < 0.1 {
                return None;
            }

            let ndc_x = quat_x / quat_w;
            let ndc_y = quat_y / quat_w;

            Some(Vector2 {
                x: (dimensions.x / 2.0 * ndc_x) + (dimensions.x / 2.0),
                y: -(dimensions.y / 2.0 * ndc_y) + (dimensions.y / 2.0),
            })
        }

        pub fn look_at_matrix(&self, to: Vector3) -> Matrix3 {
            let forward = (to - *self).normalize();
            let right = Vector3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
            .cross(&forward)
            .normalize();
            let up = forward.cross(&right);

            let mut mtx = Matrix3 { m: [0.0; 9] };
            mtx.m[0] = -right.x;
            mtx.m[1] = up.x;
            mtx.m[2] = -forward.x;
            mtx.m[3] = right.y;
            mtx.m[4] = up.y;
            mtx.m[5] = -forward.y;
            mtx.m[6] = -right.z;
            mtx.m[7] = up.z;
            mtx.m[8] = -forward.z;

            mtx
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default, Debug)]
    pub struct Vector2 {
        pub x: f32,
        pub y: f32,
    }
    impl Add for Vector2 {
        type Output = Vector2;

        fn add(self, other: Vector2) -> Vector2 {
            Vector2 {
                x: self.x + other.x,
                y: self.y + other.y,
            }
        }
    }
    impl Sub for Vector2 {
        type Output = Vector2;

        fn sub(self, other: Vector2) -> Vector2 {
            Vector2 {
                x: self.x - other.x,
                y: self.y - other.y,
            }
        }
    }
    impl Mul<f32> for Vector2 {
        type Output = Vector2;

        fn mul(self, scalar: f32) -> Vector2 {
            Vector2 {
                x: self.x * scalar,
                y: self.y * scalar,
            }
        }
    }
    impl Div<f32> for Vector2 {
        type Output = Vector2;

        fn div(self, scalar: f32) -> Vector2 {
            Vector2 {
                x: self.x / scalar,
                y: self.y / scalar,
            }
        }
    }
    impl Vector for Vector2 {
        fn dot(&self, other: &Self) -> f32 {
            self.x * other.x + self.y * other.y
        }
        fn magnitude(&self) -> f32 {
            f32::sqrt(self.x * self.x + self.y * self.y)
        }
        fn normalize(&self) -> Self {
            let mag = self.magnitude();
            const EPS: f32 = 1e-6;
            if mag <= EPS {
                return Self { x: 0.0, y: 0.0 };
            }
            Self {
                x: self.x / mag,
                y: self.y / mag,
            }
        }
    }
}

pub mod matrixes {

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Matrix3 {
        pub m: [f32; 9],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Matrix4 {
        pub m: [f32; 16],
    }
}
