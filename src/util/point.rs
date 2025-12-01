use std::ops::{Add, AddAssign, Mul, Sub};


pub const ORIGIN: Point = Point::new(0, 0);

pub const UP:        Point = Point::new( 0,-1);
pub const DOWN:      Point = Point::new( 0, 1);
pub const LEFT:      Point = Point::new(-1, 0);
pub const RIGHT:     Point = Point::new( 1, 0);

pub const UPLEFT:    Point = Point::new(-1,-1);
pub const UPRIGHT:   Point = Point::new( 1,-1); 
pub const DOWNLEFT:  Point = Point::new(-1, 1); 
pub const DOWNRIGHT: Point = Point::new( 1, 1); 

pub const DIAGONAL: [Point; 4] = [
    UPLEFT,
    UPRIGHT,
    DOWNLEFT,
    DOWNRIGHT,
];

pub const PERPENDICULAR: [Point; 4] = [
    UP,
    DOWN,
    LEFT,
    RIGHT,
];

pub const OMNIDIRECTIONAL: [Point; 8] = [
    UP,
    DOWN,
    LEFT,
    RIGHT,
    UPLEFT,
    UPRIGHT,
    DOWNLEFT,
    DOWNRIGHT,
];


#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self { Point { x, y } }

    pub fn up(self) -> Point { self + UP }
    pub fn down(self) -> Point { self + DOWN }
    pub fn left(self) -> Point { self + LEFT }
    pub fn right(self) -> Point { self + RIGHT }
    pub fn upleft(self) -> Point { self + UPLEFT }
    pub fn downleft(self) -> Point { self + DOWNLEFT }
    pub fn upright(self) -> Point { self + UPRIGHT }
    pub fn downright(self) -> Point { self + DOWNRIGHT }

    pub fn turn90(self)  -> Point { Point::new(-self.y,  self.x) }
    pub fn turn270(self) -> Point { Point::new( self.y, -self.x) }
    pub fn turn180(self) -> Point { Point::new(-self.x, -self.y) }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}