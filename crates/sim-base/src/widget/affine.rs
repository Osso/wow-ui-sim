//! Affine maps of drawn geometry, in layout units with y down.

/// Corners of a region: top left, top right, bottom right, bottom left.
pub type Quad = [[f32; 2]; 4];

/// Layout units of one raw unit of an animation origin offset.
///
/// VERIFIED (clean-room 136): the offsets are raw internal coordinates that
/// take no effective scale; one is 1280 unscaled UI units at the initial global
/// factor.
pub const RAW_ORIGIN_UNIT: f32 = 1280.0;

/// `p' = matrix * p + shift`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine2 {
    matrix: [[f32; 2]; 2],
    shift: [f32; 2],
}

impl Affine2 {
    pub const IDENTITY: Self = Self {
        matrix: [[1.0, 0.0], [0.0, 1.0]],
        shift: [0.0; 2],
    };

    pub fn translation(shift: [f32; 2]) -> Self {
        Self {
            shift,
            ..Self::IDENTITY
        }
    }

    /// The linear map `matrix` with `pivot` as its fixed point.
    pub fn about(pivot: [f32; 2], matrix: [[f32; 2]; 2]) -> Self {
        let moved = linear(matrix, pivot);
        Self {
            matrix,
            shift: [pivot[0] - moved[0], pivot[1] - moved[1]],
        }
    }

    pub fn apply(&self, point: [f32; 2]) -> [f32; 2] {
        let [x, y] = linear(self.matrix, point);
        [x + self.shift[0], y + self.shift[1]]
    }

    /// The map that applies `self` first and `next` after it.
    pub fn then(self, next: Self) -> Self {
        let column = |i: usize| linear(next.matrix, [self.matrix[0][i], self.matrix[1][i]]);
        let (first, second) = (column(0), column(1));
        Self {
            matrix: [[first[0], second[0]], [first[1], second[1]]],
            shift: next.apply(self.shift),
        }
    }

    /// `None` when the map flattens the plane, as a scale of zero does.
    pub fn inverse(&self) -> Option<Self> {
        let [[a, b], [c, d]] = self.matrix;
        let determinant = a * d - b * c;
        if determinant.abs() < 1e-6 {
            return None;
        }
        let matrix = [
            [d / determinant, -b / determinant],
            [-c / determinant, a / determinant],
        ];
        let [x, y] = linear(matrix, self.shift);
        Some(Self {
            matrix,
            shift: [-x, -y],
        })
    }

    /// Whether upright rects stay upright and are not mirrored.
    pub fn keeps_upright(&self) -> bool {
        let [[a, b], [c, d]] = self.matrix;
        b == 0.0 && c == 0.0 && a >= 0.0 && d >= 0.0
    }
}

fn linear([[a, b], [c, d]]: [[f32; 2]; 2], [x, y]: [f32; 2]) -> [f32; 2] {
    [a * x + b * y, c * x + d * y]
}

/// The point of a quad at fractions `u` from its left and `v` from its top.
pub fn point_in_quad(quad: Quad, [u, v]: [f32; 2]) -> [f32; 2] {
    let mix =
        |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    mix(mix(quad[0], quad[1], u), mix(quad[3], quad[2], u), v)
}

/// The screen vector of a raw origin offset: `x` along the top edge of the quad
/// from left to right, `y` along its left edge from bottom to top.
pub fn raw_offset_in_quad(quad: Quad, [x, y]: [f32; 2]) -> [f32; 2] {
    let right = direction(quad[0], quad[1]);
    let up = direction(quad[3], quad[0]);
    std::array::from_fn(|axis| (right[axis] * x + up[axis] * y) * RAW_ORIGIN_UNIT)
}

/// Unit vector from `from` to `to`; zero when they are the same point.
fn direction(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let [x, y] = [to[0] - from[0], to[1] - from[1]];
    let length = x.hypot(y);
    if length == 0.0 {
        return [0.0; 2];
    }
    [x / length, y / length]
}
