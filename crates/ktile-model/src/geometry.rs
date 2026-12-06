use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}
impl Size {
    pub fn new(width: u32, height: u32) -> DomainResult<Self> {
        let value = Self { width, height };
        value.validate()?;
        Ok(value)
    }
    pub fn validate(self) -> DomainResult<()> {
        if self.width == 0 || self.height == 0 {
            return Err(DomainError::InvalidGeometry(
                "width and height must be positive",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}
impl Rect {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> DomainResult<Self> {
        Ok(Self {
            origin: Point::new(x, y),
            size: Size::new(width, height)?,
        })
    }
    pub fn validate(self) -> DomainResult<()> {
        self.size.validate()
    }
    pub fn right(self) -> i64 {
        i64::from(self.origin.x) + i64::from(self.size.width)
    }
    pub fn bottom(self) -> i64 {
        i64::from(self.origin.y) + i64::from(self.size.height)
    }
    pub fn is_inside(self, bounds: Size) -> bool {
        self.origin.x >= 0
            && self.origin.y >= 0
            && self.right() <= i64::from(bounds.width)
            && self.bottom() <= i64::from(bounds.height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AspectRatio {
    pub numerator: u32,
    pub denominator: u32,
}
impl AspectRatio {
    pub fn new(numerator: u32, denominator: u32) -> DomainResult<Self> {
        let value = Self {
            numerator,
            denominator,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn validate(self) -> DomainResult<()> {
        if self.numerator == 0 || self.denominator == 0 {
            return Err(DomainError::InvalidAspectRatio);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SizeConstraints {
    pub min: Option<Size>,
    pub max: Option<Size>,
    pub increments: Option<Size>,
    pub min_aspect: Option<AspectRatio>,
    pub max_aspect: Option<AspectRatio>,
}
impl SizeConstraints {
    pub fn validate(&self) -> DomainResult<()> {
        if let Some(v) = self.min {
            v.validate()?;
        }
        if let Some(v) = self.max {
            v.validate()?;
        }
        if let Some(v) = self.increments {
            v.validate()?;
        }
        if let Some(v) = self.min_aspect {
            v.validate()?;
        }
        if let Some(v) = self.max_aspect {
            v.validate()?;
        }
        if let (Some(min), Some(max)) = (self.min, self.max)
            && (min.width > max.width || min.height > max.height)
        {
            return Err(DomainError::InvalidConstraints("minimum exceeds maximum"));
        }
        if let Some(value) = self.increments
            && (value.width == 0 || value.height == 0)
        {
            return Err(DomainError::InvalidConstraints(
                "increments must be positive",
            ));
        }
        if let (Some(min), Some(max)) = (self.min_aspect, self.max_aspect) {
            let lhs = u64::from(min.numerator) * u64::from(max.denominator);
            let rhs = u64::from(max.numerator) * u64::from(min.denominator);
            if lhs > rhs {
                return Err(DomainError::InvalidConstraints(
                    "minimum aspect ratio exceeds maximum",
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_coordinates_and_positive_dimensions() {
        assert!(Rect::new(-100, 20, 800, 600).is_ok());
        assert!(Rect::new(0, 0, 0, 10).is_err());
    }
    #[test]
    fn inverted_size_constraints_are_rejected() {
        let c = SizeConstraints {
            min: Some(Size::new(800, 600).unwrap()),
            max: Some(Size::new(400, 300).unwrap()),
            ..Default::default()
        };
        assert!(c.validate().is_err());
    }
    #[test]
    fn monitor_local_rectangles_are_bounded() {
        let rect = Rect::new(10, 10, 100, 100).unwrap();
        assert!(rect.is_inside(Size::new(200, 200).unwrap()));
        assert!(!rect.is_inside(Size::new(50, 50).unwrap()));
    }
}


/// A positive rational number normalized to its lowest terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ratio {
    numerator: u32,
    denominator: u32,
}

impl Ratio {
    pub fn new(numerator: u32, denominator: u32) -> DomainResult<Self> {
        if numerator == 0 || denominator == 0 {
            return Err(DomainError::InvalidRatio);
        }
        let divisor = gcd(numerator, denominator);
        Ok(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    pub const fn numerator(self) -> u32 {
        self.numerator
    }

    pub const fn denominator(self) -> u32 {
        self.denominator
    }
}

const fn gcd(mut left: u32, mut right: u32) -> u32 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

#[cfg(test)]
mod ratio_tests {
    use super::*;

    #[test]
    fn ratio_is_positive_and_reduced() {
        let ratio = Ratio::new(6, 8).unwrap();
        assert_eq!(ratio.numerator(), 3);
        assert_eq!(ratio.denominator(), 4);
    }

    #[test]
    fn ratio_rejects_zero_components() {
        assert_eq!(Ratio::new(0, 1), Err(DomainError::InvalidRatio));
        assert_eq!(Ratio::new(1, 0), Err(DomainError::InvalidRatio));
    }
}
