//! Normalized nested screen grid. No pointer movement or operating-system input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridError {
    UnsupportedSize,
    InvalidCell,
    InvalidDepth,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub const MAX_DEPTH: usize = 3;

pub fn center(size: u8, cells: &[u8]) -> Result<Point, GridError> {
    if ![3, 5, 7, 9].contains(&size) {
        return Err(GridError::UnsupportedSize);
    }
    if cells.is_empty() || cells.len() > MAX_DEPTH {
        return Err(GridError::InvalidDepth);
    }
    let mut x = 0_u32;
    let mut y = 0_u32;
    let mut scale = 1_u32;
    let n = u32::from(size);
    for &cell in cells {
        if cell == 0 || cell > size * size {
            return Err(GridError::InvalidCell);
        }
        let index = u32::from(cell - 1);
        x = x * n + index % n;
        y = y * n + index / n;
        scale *= n;
    }
    Ok(Point {
        x: (f64::from(x) + 0.5) / f64::from(scale),
        y: (f64::from(y) + 0.5) / f64::from(scale),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_center_is_relative_to_selected_cell() {
        let p = center(3, &[6, 2]).unwrap();
        assert!((p.x - 7.5 / 9.0).abs() < 1e-12);
        assert!((p.y - 3.5 / 9.0).abs() < 1e-12);
        assert_eq!(center(9, &[81, 81, 81]).unwrap().x, 728.5 / 729.0);
    }

    #[test]
    fn invalid_paths_are_rejected() {
        assert_eq!(center(3, &[0]), Err(GridError::InvalidCell));
        assert_eq!(center(3, &[10]), Err(GridError::InvalidCell));
        assert_eq!(center(4, &[1]), Err(GridError::UnsupportedSize));
        assert_eq!(center(9, &[]), Err(GridError::InvalidDepth));
    }
}
