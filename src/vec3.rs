use image::Rgb;
use std::{
    array::{self},
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

// Vector constants
pub const UNIT_X: Vec3 = Vec3::new(1., 0., 0.);
pub const UNIT_Y: Vec3 = Vec3::new(0., 1., 0.);
pub const UNIT_Z: Vec3 = Vec3::new(0., 0., 1.);
pub const ZERO_VEC: Vec3 = Vec3::new(0., 0., 0.);

#[derive(Copy, Clone, Default, PartialEq, Debug)]
pub struct Vec3 {
    c: [f64; 3],
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { c: [x, y, z] }
    }

    pub const fn from_array(coords: [f64; 3]) -> Self {
        Self { c: coords }
    }

    pub const fn x(&self) -> f64 {
        self.c[0]
    }

    pub const fn y(&self) -> f64 {
        self.c[1]
    }

    pub const fn z(&self) -> f64 {
        self.c[2]
    }

    pub const fn coords(&self) -> [f64; 3] {
        self.c
    }

    pub fn length_squared(&self) -> f64 {
        self.x() * self.x() + self.y() * self.y() + self.z() * self.z()
    }

    pub fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn normalize(&self) -> Self {
        let length = self.length();

        assert!(
            length != 0. && length.is_finite(),
            "Cannot normalize a zero or non-finite vector"
        );

        let [x, y, z] = self.c.map(|x| x / length);

        Self::new(x, y, z)
    }

    pub fn with_length(&self, new_length: f64) -> Self {
        let length = self.length();

        assert!(
            length != 0. && length.is_finite(),
            "Cannot change length of a zero or non-finite vector"
        );

        let [x, y, z] = self.c.map(|x| x / length * new_length);

        Self::new(x, y, z)
    }

    pub fn dot(&self, other: Self) -> f64 {
        self.x() * other.x() + self.y() * other.y() + self.z() * other.z()
    }

    pub fn cross(&self, other: Self) -> Self {
        let x = self.y() * other.z() - self.z() * other.y();
        let y = -(self.x() * other.z() - self.z() * other.x());
        let z = self.x() * other.y() - self.y() * other.x();

        Self::new(x, y, z)
    }

    pub fn map(&self, func: impl Fn(f64) -> f64) -> Self {
        Self::from_array(self.coords().map(func))
    }

    pub fn operator(&self, other: &Self, func: impl Fn(f64, f64) -> f64) -> Self {
        let coords: [f64; 3] = array::from_fn(|i| func(self.coords()[i], other.coords()[i]));
        Self::from_array(coords)
    }

    pub fn to_rgb(&self) -> Rgb<u8> {
        let coords: [u8; 3] = self.coords().map(|x| (x.clamp(0.0, 1.0) * 255.999) as u8);
        Rgb(coords)
    }

    pub fn random() -> Self {
        let coords: [f64; 3] = array::from_fn(|_| fastrand::f64());
        Self::from_array(coords)
    }

    pub fn random_unit_vec() -> Vec3 {
        loop {
            let vec = Self::from_array(array::from_fn(|_| fastrand::f64() * 2.0 - 1.0));
            let len_sq = vec.length_squared();
            if len_sq > 1e-160 && len_sq <= 1.0 {
                return vec / len_sq.sqrt();
            }
        }
    }

    pub fn random_on_unit_disk() -> Vec3 {
        loop {
            let vec = Vec3::new(
                fastrand::f64() * 2.0 - 1.0,
                fastrand::f64() * 2.0 - 1.0,
                0.0,
            );
            if vec.length_squared() < 1.0 {
                return vec;
            }
        }
    }

    pub fn near_zero(&self) -> bool {
        const LIMIT: f64 = 1e-8;
        self.x().abs() < LIMIT && self.y().abs() < LIMIT && self.z().abs() < LIMIT
    }

    pub fn reflect(&self, normal: Self) -> Self {
        let scaled_normal = -self.dot(normal) * normal;
        *self + 2.0 * scaled_normal
    }

    pub fn refract(&self, normal: Self, refract_ratio: f64) -> Self {
        let perpendicular = refract_ratio * (*self + (-self.dot(normal) * normal));
        let perp_length = perpendicular.length();
        let parallel = -(1.0 - perp_length * perp_length).sqrt() * normal;
        perpendicular + parallel
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x() + rhs.x(), self.y() + rhs.y(), self.z() + rhs.z())
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x() - rhs.x(), self.y() - rhs.y(), self.z() - rhs.z())
    }
}

impl SubAssign for Vec3 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Add<f64> for Vec3 {
    type Output = Self;

    fn add(self, rhs: f64) -> Self::Output {
        Self::new(self.x() + rhs, self.y() + rhs, self.z() + rhs)
    }
}

impl AddAssign<f64> for Vec3 {
    fn add_assign(&mut self, rhs: f64) {
        *self = *self + rhs;
    }
}

impl Sub<f64> for Vec3 {
    type Output = Self;

    fn sub(self, rhs: f64) -> Self::Output {
        Self::new(self.x() - rhs, self.y() - rhs, self.z() - rhs)
    }
}

impl SubAssign<f64> for Vec3 {
    fn sub_assign(&mut self, rhs: f64) {
        *self = *self - rhs;
    }
}

/// Element-wise multiplication
impl Mul for Vec3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.x() * rhs.x(), self.y() * rhs.y(), self.z() * rhs.z())
    }
}

impl MulAssign for Vec3 {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

/// Element-wise division
impl Div for Vec3 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self::new(self.x() / rhs.x(), self.y() / rhs.y(), self.z() / rhs.z())
    }
}

impl DivAssign for Vec3 {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

/// Scalar multiplication
impl Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::new(self.x() * rhs, self.y() * rhs, self.z() * rhs)
    }
}

impl Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3::new(rhs.x() * self, rhs.y() * self, rhs.z() * self)
    }
}

impl MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

/// Scalar division
impl Div<f64> for Vec3 {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.x() / rhs, self.y() / rhs, self.z() / rhs)
    }
}

impl DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::fmt::Display for Vec3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let result = write!(f, "({} {} {})", self.x(), self.y(), self.z());
        result
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x(), -self.y(), -self.z())
    }
}

pub type Color = Vec3;
