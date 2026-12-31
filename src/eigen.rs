//! # Eigenvectors, and PCA — the mathematics
//!
//! Maths only, as always.
//!
//! ---
//!
//! ## 1. The question
//!
//! A matrix transforms space: it takes every vector somewhere else, usually
//! pointing a different way. But for almost any matrix there are a few special
//! directions that come out **pointing exactly as they went in**, merely
//! stretched:
//!
//! ```text
//! A v = lambda v
//! ```
//!
//! `v` is an **eigenvector** — a direction the transformation leaves alone —
//! and `lambda` its **eigenvalue**, the stretch factor. They are the
//! transformation's own natural axes, the ones it would have chosen for
//! itself.
//!
//! ## 2. You have met the eigenvalue rule three times already
//!
//! Apply `A` repeatedly to an eigenvector and the eigenvalue just compounds:
//!
//! ```text
//! A^n v = lambda^n v
//! ```
//!
//! So `|lambda|` decides everything about the long run: below 1 it decays,
//! above 1 it explodes, exactly 1 it persists. That is **the same rule** as:
//!
//! | where | the quantity |
//! |---|---|
//! | `complex.rs` | `\|z\|` — powers of a complex number spiral in or out |
//! | `dynamics.rs` | `lambda = -zeta*wn + i*wd` — the damped oscillator |
//! | `rigid.rs` / integrators | whether explicit Euler gains energy |
//!
//! And it is not an analogy. The damped oscillator's `lambda` **is** an
//! eigenvalue: write `theta_ddot + 2 zeta wn theta_dot + wn^2 theta = 0` as a
//! 2x2 system in `(theta, theta_dot)` and solve `det(A - lambda I) = 0`. The
//! spiral you dragged around in Desmos was an eigenvalue with a non-zero
//! imaginary part.
//!
//! **Complex eigenvalues mean rotation.** A real eigenvalue says "this
//! direction is preserved"; a complex pair says "no direction is preserved,
//! the plane turns."
//!
//! ## 3. Symmetric matrices are the good case
//!
//! If `A = A^T` then — the **spectral theorem** — all its eigenvalues are
//! real, and its eigenvectors are **mutually perpendicular**. No rotation, no
//! complex parts, just three clean axes with a stretch along each.
//!
//! That matters because the two symmetric matrices worth knowing are both
//! already in this crate:
//!
//! * the **inertia tensor** from `body3.rs` — its eigenvectors are the
//!   principal axes of rotation, the ones Euler's equations are written in;
//! * the **covariance matrix** of a point cloud — its eigenvectors are the
//!   directions the data actually spreads along.
//!
//! Same theorem. One tells a tumbling box which way to spin; the other tells a
//! dataset which of its features are really one feature.
//!
//! ## 4. PCA in three lines
//!
//! ```text
//! 1. centre the data          x_i <- x_i - mean
//! 2. covariance               C = (1/n) sum x_i x_i^T
//! 3. eigen-decompose C        axes = eigenvectors, spread = sqrt(eigenvalues)
//! ```
//!
//! The eigenvector with the largest eigenvalue is the direction of greatest
//! variance. Keep the top few and you have thrown away dimensions while losing
//! as little spread as possible — which is dimensionality reduction, and is
//! also how you fit a tight oriented box around a mesh.
//!
//! ## 5. Two ways to actually compute them
//!
//! **Power iteration** — multiply a random vector by `A` over and over,
//! renormalising. Every application multiplies each eigen-component by its own
//! eigenvalue, so the largest one wins by a factor of `(l1/l2)^n` and the
//! others are ground away. Five lines, and it is literally the spiral from C1
//! run in a space of directions.
//!
//! **Jacobi rotations** — for a symmetric matrix, repeatedly find the biggest
//! off-diagonal entry and apply the plane rotation that zeroes it. Each
//! rotation disturbs the others slightly, so you sweep until the off-diagonal
//! mass is negligible. It is Gauss-Seidel again — the same "fix one, disturb
//! the rest, repeat" as the contact solver in `rigid.rs` and the constraint
//! solver in `soft.rs`.
//!
//! ## 6. The eigenvector a 3-D engine actually needs
//!
//! Everything above is the **symmetric** story, and it is the comfortable one:
//! real eigenvalues, perpendicular axes, two good algorithms. The case a
//! renderer runs into every frame is the other one.
//!
//! **A rotation matrix is not symmetric.** That is not an inconvenience, it is
//! the definition — `R^T = R^-1`, so `R = R^T` would mean `R` undoes itself,
//! and the only rotations that do are the identity and the half-turns. So:
//!
//! | routine | what happens on a rotation |
//! |---|---|
//! | [`M3::symmetric_eigen`] | assumes `A = A^T`; returns nonsense, silently |
//! | [`M3::power_iteration`] | needs one `\|lambda\|` to be biggest; a rotation's are **all exactly 1**, so nothing ever wins |
//!
//! And yet the rotation has the single most useful eigenvector there is. Its
//! eigenvalues are `1`, `e^{i theta}`, `e^{-i theta}`. The complex pair is the
//! plane that turns — no direction in it survives, so there is no real
//! eigenvector to find there. The lone real eigenvalue is `1`, and **its
//! eigenvector is the axis**: the one direction the rotation leaves exactly
//! where it was. [`M3::rotation_axis_angle`] reads it straight off the skew
//! part; `det(R - I) = 0` and a null space find the same vector by a route
//! with nothing in common, and `the_axis_of_a_rotation_is_its_eigenvector_for_one`
//! insists the two agree.
//!
//! That is also the answer to "why does a rotation have one axis and not
//! three": because a cubic with real coefficients has either one real root or
//! three, and a turning plane has used up two of them on a conjugate pair.
//! **Complex eigenvalues mean rotation** — the same sentence as in section 2,
//! now with a geometry attached.
//!
//! ### Two numerical traps, both found by measuring rather than reasoning
//!
//! * **A half-turn kills the easy formula.** At `theta = pi` the skew part of
//!   `R` is exactly zero, so the one-line axis is the zero vector. The axis is
//!   still there, in `R + I = 2 n n^T`. Flipping a thing end for end is not an
//!   exotic case in a game.
//! * **A small turn nearly kills the cubic.** Its discriminant is about
//!   `theta^6 / 27` — four parts in a hundred trillion at a hundredth of a
//!   radian. The first version of [`M3::real_eigenvalues`] compared that to a
//!   fixed `1e-12`, concluded it was zero, took the three-real-roots branch
//!   and *invented two eigenvalues that were not there*. The threshold has to
//!   be relative to the terms that made it. One frame of anything spinning is
//!   a small turn.
//!
//! A third, for the road: when you know an eigenvalue exactly — and for a
//! rotation you know it is `1` — **use the exact one, not the one you
//! computed**. Near the identity `R - lambda I` is so nearly singular that the
//! last few digits of `lambda` swing the direction right round. Verifying that
//! the solver finds `1` and then discarding its answer in favour of `1` is not
//! cheating; it is the whole value of knowing the theory.

use crate::vec3::V3;

/// A 3x3 matrix, row-major.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M3(pub [[f64; 3]; 3]);

impl M3 {
    pub const ZERO: M3 = M3([[0.0; 3]; 3]);

    pub fn identity() -> M3 {
        M3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
    }

    pub fn diag(d: V3) -> M3 {
        M3([[d.x, 0.0, 0.0], [0.0, d.y, 0.0], [0.0, 0.0, d.z]])
    }

    /// Outer product `v v^T` — the building block of a covariance matrix.
    pub fn outer(v: V3) -> M3 {
        let a = [v.x, v.y, v.z];
        let mut m = [[0.0; 3]; 3];
        for (i, mi) in m.iter_mut().enumerate() {
            for (j, mij) in mi.iter_mut().enumerate() {
                *mij = a[i] * a[j];
            }
        }
        M3(m)
    }

    pub fn mul_v(&self, v: V3) -> V3 {
        let a = [v.x, v.y, v.z];
        let r = |i: usize| self.0[i][0] * a[0] + self.0[i][1] * a[1] + self.0[i][2] * a[2];
        V3::new(r(0), r(1), r(2))
    }

    pub fn mul(&self, o: &M3) -> M3 {
        let mut m = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] = (0..3).map(|k| self.0[i][k] * o.0[k][j]).sum();
            }
        }
        M3(m)
    }

    pub fn transpose(&self) -> M3 {
        let mut m = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] = self.0[j][i];
            }
        }
        M3(m)
    }

    pub fn add(&self, o: &M3) -> M3 {
        let mut m = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] = self.0[i][j] + o.0[i][j];
            }
        }
        M3(m)
    }

    pub fn scale(&self, s: f64) -> M3 {
        let mut m = self.0;
        for r in m.iter_mut() {
            for x in r.iter_mut() {
                *x *= s;
            }
        }
        M3(m)
    }

    pub fn trace(&self) -> f64 {
        self.0[0][0] + self.0[1][1] + self.0[2][2]
    }

    /// Total magnitude off the diagonal — Jacobi drives this to zero.
    pub fn off_diagonal_norm(&self) -> f64 {
        let mut s = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                if i != j {
                    s += self.0[i][j] * self.0[i][j];
                }
            }
        }
        s.sqrt()
    }

    pub fn is_symmetric(&self, tol: f64) -> bool {
        (0..3).all(|i| (0..3).all(|j| (self.0[i][j] - self.0[j][i]).abs() < tol))
    }

    /// The determinant: the factor by which the matrix scales volume, and
    /// negative if it turns the space inside out.
    pub fn det(&self) -> f64 {
        let m = &self.0;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }

    /// Whether this is a **rotation**: it preserves every length and angle,
    /// and does not mirror. `R^T R = I` and `det R = +1`.
    ///
    /// Both halves matter. Orthogonal alone admits reflections, whose
    /// determinant is -1; a reflection has an eigenvalue of -1 where a
    /// rotation has +1, and the two are not interchangeable in a renderer --
    /// mirroring flips every triangle's winding and turns backface culling
    /// inside out.
    pub fn is_rotation(&self, tol: f64) -> bool {
        let i = self.transpose().mul(self);
        let d = i.add(&M3::identity().scale(-1.0));
        (0..3).all(|r| (0..3).all(|c| d.0[r][c].abs() < tol)) && (self.det() - 1.0).abs() < tol
    }

    /// **The axis of a rotation: its eigenvector for `lambda = 1`.**
    ///
    /// This is the one eigenvector a 3-D engine cannot do without, and
    /// neither [`M3::symmetric_eigen`] nor [`M3::power_iteration`] can find
    /// it:
    ///
    /// * Jacobi *assumes* `A = A^T`. A rotation is not symmetric -- that is
    ///   precisely what makes it a rotation -- so it returns nonsense without
    ///   complaining.
    /// * Power iteration needs one eigenvalue to be bigger than the others.
    ///   A rotation's are `1`, `e^{i theta}` and `e^{-i theta}`, all of
    ///   magnitude exactly one, so nothing ever wins and it never converges.
    ///
    /// The structure gives it up without an eigensolver at all. Split `R` into
    /// its symmetric and skew halves. For a rotation by `theta` about unit
    /// axis `n`:
    ///
    /// ```text
    /// trace(R) = 1 + 2 cos(theta)                      the angle
    /// R - R^T  = 2 sin(theta) * [n]_x                  the axis
    /// ```
    ///
    /// where `[n]_x` is the cross-product matrix, so reading the three
    /// off-diagonal differences off gives `2 sin(theta) * n` directly. One
    /// subtraction and a normalise.
    ///
    /// **The half-turn is the case that bites.** At `theta = pi`, `sin` is
    /// zero and the skew part vanishes entirely -- the shortcut gives the zero
    /// vector and no axis. But `R + I = 2 n n^T` there, so every column of
    /// `R + I` lies *along* `n`, and the longest of them is the axis. A
    /// 180-degree turn is not a rare case in a game; it is what you get every
    /// time something is flipped end for end.
    ///
    /// Returns `None` if this is not a rotation. The identity has no unique
    /// axis, so it comes back as `(0, 0, 1)` with an angle of zero.
    pub fn rotation_axis_angle(&self) -> Option<(V3, f64)> {
        if !self.is_rotation(1e-6) {
            return None;
        }
        let m = &self.0;
        // cos comes from the trace; clamped because a matrix that has been
        // multiplied a few thousand times drifts, and `acos(1.0000000001)` is
        // NaN rather than zero.
        let cos = ((self.trace() - 1.0) * 0.5).clamp(-1.0, 1.0);
        let skew = V3::new(
            m[2][1] - m[1][2],
            m[0][2] - m[2][0],
            m[1][0] - m[0][1],
        );
        let two_sin = skew.norm();
        if two_sin > 1e-9 {
            // The ordinary case. `atan2` rather than `acos` so the angle stays
            // accurate near zero and near pi, where `acos` loses most of its
            // significant figures to a flat gradient.
            return Some((skew.scale(1.0 / two_sin), (two_sin * 0.5).atan2(cos)));
        }
        if cos > 0.0 {
            // No turn at all.
            return Some((V3::new(0.0, 0.0, 1.0), 0.0));
        }
        // A half-turn: take the axis out of `R + I = 2 n n^T`.
        let p = self.add(&M3::identity());
        let mut best = V3::new(0.0, 0.0, 0.0);
        for c in 0..3 {
            let col = V3::new(p.0[0][c], p.0[1][c], p.0[2][c]);
            if col.norm_sq() > best.norm_sq() {
                best = col;
            }
        }
        if best.norm_sq() < 1e-18 {
            return None;
        }
        Some((best.unit(), std::f64::consts::PI))
    }

    /// The **real** eigenvalues, as roots of `det(A - lambda I) = 0`.
    ///
    /// A real 3x3 has a real cubic characteristic polynomial, so it always has
    /// at least one real root -- and either one or three. One real root means
    /// the other two are a conjugate pair, which is the algebraic signature of
    /// *a plane that turns*: no direction in it survives, so there is no real
    /// eigenvector there to find. That is exactly a rotation, and it is why a
    /// rotation has precisely one axis rather than three.
    ///
    /// Solved by the trigonometric method for a depressed cubic rather than by
    /// iterating, so a repeated root does not cost accuracy. Roots are
    /// returned in descending order.
    pub fn real_eigenvalues(&self) -> Vec<f64> {
        // lambda^3 - c2 lambda^2 + c1 lambda - c0, with the invariants:
        let c2 = self.trace();
        let m = &self.0;
        let c1 = m[0][0] * m[1][1] - m[0][1] * m[1][0] + m[0][0] * m[2][2] - m[0][2] * m[2][0]
            + m[1][1] * m[2][2]
            - m[1][2] * m[2][1];
        let c0 = self.det();

        // Depress: lambda = t + c2/3 kills the quadratic term.
        let s = c2 / 3.0;
        let p = c1 - c2 * c2 / 3.0;
        let q = c0 - c1 * c2 / 3.0 + 2.0 * c2 * c2 * c2 / 27.0;
        // t^3 + p t = q
        let disc = (q * q) / 4.0 + (p * p * p) / 27.0;

        // **The threshold has to be relative, not a fixed 1e-12.**
        //
        // A rotation by a small angle `th` has `p ~ th^2` and `q ~ th^4/3`, so
        // its discriminant is about `th^6 / 27` -- at `th = 0.01` that is
        // 4e-14, under any absolute floor one might pick, and the solver then
        // takes the three-real-roots branch and *invents two roots that do not
        // exist*. It is not a precision problem: a small rotation genuinely
        // has one real eigenvalue, and it was being reported as three.
        //
        // Comparing against the size of the terms that made it asks the right
        // question -- is the discriminant positive, or is it zero and merely
        // noisy? -- at every scale.
        let scale = (q * q / 4.0).abs().max((p * p * p / 27.0).abs());
        let decisive = scale > 0.0 && disc / scale > 1e-10;

        let mut roots = if decisive && disc > 0.0 {
            // One real root. Cardano, in the form that does not cancel: taking
            // the cube root of the LARGER of the two terms and recovering the
            // other from `u * v = -p / 3` avoids subtracting two nearly equal
            // cube roots, which at small angles threw away every significant
            // figure of an answer that is exactly 1.
            let root_disc = disc.sqrt();
            let half_q = q / 2.0;
            let bigger = if half_q >= 0.0 { half_q + root_disc } else { half_q - root_disc };
            let u = bigger.cbrt();
            let t = if u.abs() < 1e-300 { q.cbrt() } else { u - p / (3.0 * u) };
            vec![t + s]
        } else {
            // Three real roots, all distinct or some repeated. Casus
            // irreducibilis: Cardano would route through complex numbers to
            // reach real answers, so use the trigonometric form instead.
            let r = (-p / 3.0).max(0.0).sqrt();
            let cos_arg = if r.abs() < 1e-18 {
                0.0
            } else {
                (q / (2.0 * r * r * r)).clamp(-1.0, 1.0)
            };
            let phi = cos_arg.acos() / 3.0;
            let tau = std::f64::consts::TAU;
            (0..3)
                .map(|k| 2.0 * r * (phi - tau * k as f64 / 3.0).cos() + s)
                .collect()
        };
        roots.sort_by(|a, b| b.partial_cmp(a).unwrap());
        roots
    }

    /// An eigenvector for a known real eigenvalue: a non-zero vector in the
    /// null space of `A - lambda I`.
    ///
    /// Found by taking the cross product of two rows of `A - lambda I`. Any
    /// vector in the null space is perpendicular to every row, and the cross
    /// product of two independent rows is exactly that. The largest of the
    /// three candidate pairs is used, because two nearly parallel rows give a
    /// cross product that is nearly zero and all round-off.
    pub fn eigenvector_for(&self, lambda: f64) -> Option<V3> {
        let a = self.add(&M3::identity().scale(-lambda));
        let rows = [
            V3::new(a.0[0][0], a.0[0][1], a.0[0][2]),
            V3::new(a.0[1][0], a.0[1][1], a.0[1][2]),
            V3::new(a.0[2][0], a.0[2][1], a.0[2][2]),
        ];
        let mut best = V3::new(0.0, 0.0, 0.0);
        for i in 0..3 {
            let c = rows[i].cross(rows[(i + 1) % 3]);
            if c.norm_sq() > best.norm_sq() {
                best = c;
            }
        }
        if best.norm_sq() < 1e-16 {
            return None;
        }
        Some(best.unit())
    }

    /// The rotation matrix a quaternion stands for: its rotated basis vectors,
    /// written as columns.
    ///
    /// The bridge between `quat.rs` and this file. A quaternion stores an axis
    /// and an angle more or less directly; a matrix buries them, and
    /// [`M3::rotation_axis_angle`] digs them back out. That the two agree is
    /// not a coincidence to be checked once -- it is the claim that an
    /// eigenvector is a real thing about the transformation and not an
    /// artefact of how it was written down.
    pub fn from_rotation(q: crate::quat::Q) -> M3 {
        let (r, u, f) = q.basis();
        M3([[r.x, u.x, f.x], [r.y, u.y, f.y], [r.z, u.z, f.z]])
    }

    /// **Power iteration.** Multiply and renormalise until the direction stops
    /// moving. Returns `(eigenvalue, eigenvector)` for the largest `|lambda|`.
    ///
    /// Each multiplication scales every eigen-component by its own eigenvalue,
    /// so after `n` steps the dominant one leads the runner-up by
    /// `(l1/l2)^n`. It converges slowly when those are close, and not at all
    /// when they are equal — there is a test for both.
    pub fn power_iteration(&self, iters: usize) -> (f64, V3) {
        // a start vector that is unlikely to be exactly orthogonal to the
        // eigenvector we want
        let mut v = V3::new(0.5773, 0.5774, 0.5775).unit();
        for _ in 0..iters {
            let w = self.mul_v(v);
            let n = w.norm();
            if n < 1e-300 {
                return (0.0, v);
            }
            v = w.scale(1.0 / n);
        }
        // Rayleigh quotient: the best eigenvalue estimate for this direction
        let lambda = v.dot(self.mul_v(v)) / v.norm_sq();
        (lambda, v)
    }

    /// **Jacobi eigendecomposition** for a symmetric matrix.
    ///
    /// Returns eigenvalues sorted **descending** with their eigenvectors —
    /// which is the order PCA wants, since the first is then the direction of
    /// greatest spread.
    ///
    /// Each sweep rotates away the largest off-diagonal entry. That disturbs
    /// the ones already zeroed, so it iterates — the same relaxation shape as
    /// the solvers in `rigid.rs` and `soft.rs`.
    pub fn symmetric_eigen(&self) -> (V3, [V3; 3]) {
        let mut a = self.0;
        let mut v = M3::identity().0; // accumulates the rotations

        for _ in 0..64 {
            // largest off-diagonal entry
            let (mut p, mut q, mut best) = (0usize, 1usize, 0.0);
            for i in 0..3 {
                for j in (i + 1)..3 {
                    if a[i][j].abs() > best {
                        best = a[i][j].abs();
                        p = i;
                        q = j;
                    }
                }
            }
            if best < 1e-14 {
                break;
            }

            // the rotation angle that makes a[p][q] exactly zero
            let theta = 0.5 * (a[q][q] - a[p][p]) / a[p][q];
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;

            // A <- J^T A J
            for k in 0..3 {
                let (akp, akq) = (a[k][p], a[k][q]);
                a[k][p] = c * akp - s * akq;
                a[k][q] = s * akp + c * akq;
            }
            for k in 0..3 {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c * apk - s * aqk;
                a[q][k] = s * apk + c * aqk;
            }
            // V <- V J, so the columns end up as the eigenvectors
            for k in 0..3 {
                let (vkp, vkq) = (v[k][p], v[k][q]);
                v[k][p] = c * vkp - s * vkq;
                v[k][q] = s * vkp + c * vkq;
            }
        }

        let mut pairs = [
            (a[0][0], V3::new(v[0][0], v[1][0], v[2][0])),
            (a[1][1], V3::new(v[0][1], v[1][1], v[2][1])),
            (a[2][2], V3::new(v[0][2], v[1][2], v[2][2])),
        ];
        pairs.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
        (
            V3::new(pairs[0].0, pairs[1].0, pairs[2].0),
            [pairs[0].1.unit(), pairs[1].1.unit(), pairs[2].1.unit()],
        )
    }
}

/// Mean and covariance of a point cloud. The covariance is symmetric by
/// construction — it is a sum of outer products `x x^T`.
pub fn covariance(points: &[V3]) -> (V3, M3) {
    let n = points.len().max(1) as f64;
    let mean = points.iter().fold(V3::ZERO, |a, &p| a + p).scale(1.0 / n);
    let mut c = M3::ZERO;
    for &p in points {
        c = c.add(&M3::outer(p - mean));
    }
    (mean, c.scale(1.0 / n))
}

/// The result of a principal component analysis.
#[derive(Clone, Copy, Debug)]
pub struct Pca {
    pub mean: V3,
    /// Orthonormal, ordered by decreasing variance.
    pub axes: [V3; 3],
    /// Variance along each axis — the eigenvalues.
    pub variance: V3,
}

impl Pca {
    /// Fraction of the total spread captured by the first `k` axes. The number
    /// quoted as "variance explained".
    pub fn explained(&self, k: usize) -> f64 {
        let v = [self.variance.x, self.variance.y, self.variance.z];
        let total: f64 = v.iter().sum();
        if total <= 0.0 {
            return 1.0;
        }
        v.iter().take(k).sum::<f64>() / total
    }

    /// Express a point in the PCA frame — this is the projection that
    /// dimensionality reduction keeps the first components of.
    pub fn project(&self, p: V3) -> V3 {
        let d = p - self.mean;
        V3::new(d.dot(self.axes[0]), d.dot(self.axes[1]), d.dot(self.axes[2]))
    }

    pub fn unproject(&self, c: V3) -> V3 {
        self.mean + self.axes[0].scale(c.x) + self.axes[1].scale(c.y) + self.axes[2].scale(c.z)
    }
}

pub fn pca(points: &[V3]) -> Pca {
    let (mean, cov) = covariance(points);
    let (variance, axes) = cov.symmetric_eigen();
    Pca { mean, axes, variance }
}

/// Half-extents of the tightest box aligned to the PCA axes, and its centre.
///
/// The graphics use of exactly the same decomposition the data people use for
/// feature reduction: an oriented bounding box hugs an elongated shape far
/// more tightly than an axis-aligned one.
pub fn oriented_bounds(points: &[V3], p: &Pca) -> (V3, V3) {
    let (mut lo, mut hi) = (
        V3::new(f64::MAX, f64::MAX, f64::MAX),
        V3::new(f64::MIN, f64::MIN, f64::MIN),
    );
    for &q in points {
        let c = p.project(q);
        lo = V3::new(lo.x.min(c.x), lo.y.min(c.y), lo.z.min(c.z));
        hi = V3::new(hi.x.max(c.x), hi.y.max(c.y), hi.z.max(c.z));
    }
    let half = (hi - lo).scale(0.5);
    let centre = p.unproject((hi + lo).scale(0.5));
    (half, centre)
}

/// Axis-aligned half-extents and centre, for comparison.
pub fn axis_aligned_bounds(points: &[V3]) -> (V3, V3) {
    let (mut lo, mut hi) = (
        V3::new(f64::MAX, f64::MAX, f64::MAX),
        V3::new(f64::MIN, f64::MIN, f64::MIN),
    );
    for &q in points {
        lo = V3::new(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z));
        hi = V3::new(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z));
    }
    ((hi - lo).scale(0.5), (hi + lo).scale(0.5))
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() < tol
    }
    fn close_v(a: V3, b: V3, tol: f64) -> bool {
        (a - b).norm() < tol
    }
    /// Eigenvectors are only defined up to sign, so compare directions.
    fn parallel(a: V3, b: V3, tol: f64) -> bool {
        a.unit().cross(b.unit()).norm() < tol
    }

    // ----------------------------------------------------------------------
    // The axis of a rotation
    // ----------------------------------------------------------------------

    use crate::quat::Q;

    /// A spread of axes and angles to try everything against, including the
    /// two that break the ordinary formula: no turn at all, and a half-turn.
    fn turns() -> Vec<(V3, f64)> {
        let axes = [
            V3::new(0.0, 0.0, 1.0),
            V3::new(1.0, 0.0, 0.0),
            V3::new(0.0, 1.0, 0.0),
            V3::new(1.0, 1.0, 0.0).unit(),
            V3::new(0.4, -1.0, 0.3).unit(),
            V3::new(-0.7, 0.2, 0.9).unit(),
        ];
        let angles = [
            0.0,
            0.001,
            0.4,
            1.0,
            std::f64::consts::FRAC_PI_2,
            2.5,
            std::f64::consts::PI - 1e-7,
            std::f64::consts::PI,
        ];
        let mut out = Vec::new();
        for a in axes {
            for t in angles {
                out.push((a, t));
            }
        }
        out
    }

    /// ★ **The axis of a spin is its eigenvector for `lambda = 1`.**
    ///
    /// Not a slogan: both sides are computed, by routes with nothing in
    /// common, and compared. The left-hand side comes out of the skew part of
    /// the matrix in one subtraction. The right-hand side comes from solving
    /// the characteristic cubic for its real root and then finding the null
    /// space of `R - I` by crossing two of its rows. If an eigenvector were an
    /// artefact of how the rotation happened to be written down, these would
    /// not agree.
    #[test]
    fn the_axis_of_a_rotation_is_its_eigenvector_for_one() {
        for (axis, angle) in turns() {
            let r = M3::from_rotation(Q::from_axis_angle(axis, angle));
            let (got, _) = r.rotation_axis_angle().expect("a rotation has an axis");

            // The eigen route, knowing nothing of the shortcut.
            let lambdas = r.real_eigenvalues();
            let one = lambdas
                .iter()
                .copied()
                .min_by(|a, b| (a - 1.0).abs().partial_cmp(&(b - 1.0).abs()).unwrap())
                .unwrap();
            assert!(
                close(one, 1.0, 1e-6),
                "a rotation by {angle} has no eigenvalue 1: {lambdas:?}"
            );

            if angle.abs() < 1e-6 {
                continue; // the identity turns everything: every direction is an axis
            }
            // **Use the eigenvalue theory gives you, not the one you just
            // computed.** `lambda = 1` is exact for every rotation; the root
            // out of the cubic is merely close, and near the identity the
            // matrix `R - lambda I` is so nearly singular that the root's last
            // few digits swing the direction about. Checked above that the
            // cubic finds 1 -- then thrown away in favour of 1.
            let v = r.eigenvector_for(1.0).expect("lambda = 1 has an eigenvector");
            assert!(
                parallel(v, got, 1e-5),
                "turning {angle} about {axis:?}: the skew part says {got:?}, the null space of R - I says {v:?}"
            );
            assert!(parallel(v, axis, 1e-5), "neither of them is the axis it was built from");

            // And the definition, which is what an eigenvector actually means:
            // this direction comes out of the rotation pointing where it went in.
            assert!(close_v(r.mul_v(v), v, 1e-6), "the axis moved");
        }
    }

    /// The axis and angle survive the round trip through a matrix, which is
    /// the only reason it is safe to store a rotation as one.
    #[test]
    fn a_turn_survives_being_written_as_a_matrix() {
        for (axis, angle) in turns() {
            let r = M3::from_rotation(Q::from_axis_angle(axis, angle));
            let (got_axis, got_angle) = r.rotation_axis_angle().unwrap();
            assert!(close(got_angle, angle, 1e-5), "turned {angle}, read back {got_angle}");
            if angle.abs() > 1e-6 {
                assert!(parallel(got_axis, axis, 1e-5), "axis came back as {got_axis:?}");
            }
            // Rebuilt from what was read back, it is the same rotation.
            let again = M3::from_rotation(Q::from_axis_angle(got_axis, got_angle));
            for c in 0..3 {
                let e = V3::new((c == 0) as u8 as f64, (c == 1) as u8 as f64, (c == 2) as u8 as f64);
                assert!(close_v(r.mul_v(e), again.mul_v(e), 1e-6), "a different rotation came back");
            }
        }
    }

    /// **A half-turn is where the easy formula gives up.**
    ///
    /// At `theta = pi` the skew part of `R` is exactly zero, so the one-line
    /// axis is the zero vector and there is nothing to normalise. The axis is
    /// still there -- it has to be, something flipped end for end turned about
    /// *something* -- and `R + I = 2 n n^T` still holds. Flipping a thing back
    /// to front is not an exotic case in a game, so this is its own test.
    #[test]
    fn a_half_turn_still_has_an_axis_even_though_the_skew_part_vanishes() {
        for axis in [
            V3::new(0.0, 0.0, 1.0),
            V3::new(0.0, 1.0, 0.0),
            V3::new(1.0, 1.0, 1.0).unit(),
            V3::new(-0.3, 0.8, 0.5).unit(),
        ] {
            let r = M3::from_rotation(Q::from_axis_angle(axis, std::f64::consts::PI));
            // The shortcut really is dead here, which is the point.
            let m = &r.0;
            let skew = V3::new(m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]);
            assert!(skew.norm() < 1e-9, "the skew part was supposed to vanish");

            let (got, angle) = r.rotation_axis_angle().expect("a half-turn is still a rotation");
            assert!(close(angle, std::f64::consts::PI, 1e-6));
            assert!(parallel(got, axis, 1e-7), "half-turn about {axis:?} read as {got:?}");
            assert!(close_v(r.mul_v(got), got, 1e-9), "the axis of a half-turn moved");
        }
    }

    /// **Why a rotation has one axis and not three.**
    ///
    /// A turn by anything other than 0 or pi leaves exactly one real
    /// eigenvalue; the other two are a conjugate pair on the unit circle.
    /// Complex eigenvalues mean *the plane turns* -- no direction in it is
    /// preserved, so there is no real eigenvector there to find. The count of
    /// real roots is that fact, in arithmetic.
    #[test]
    fn a_turning_plane_leaves_no_direction_behind() {
        // The small angles are not padding. A rotation by `th` has a
        // discriminant of about `th^6 / 27` -- 4e-14 at a hundredth of a
        // radian -- and the first version of the cubic solver compared that
        // against a fixed 1e-12, decided it was zero, took the three-real-
        // roots branch and INVENTED TWO EIGENVALUES THAT DO NOT EXIST. A
        // small turn is the commonest rotation there is: it is one frame of
        // anything spinning.
        for angle in [0.0005, 0.001, 0.01, 0.1, 0.3, 1.0, 2.0, 3.0] {
            let r = M3::from_rotation(Q::from_axis_angle(V3::new(0.3, 0.6, -0.2).unit(), angle));
            let real = r.real_eigenvalues();
            assert_eq!(
                real.len(),
                1,
                "turning by {angle} left {} real eigenvalues: {real:?}",
                real.len()
            );
            assert!(close(real[0], 1.0, 1e-7), "the one survivor is not 1 but {}", real[0]);
        }
        // At a half-turn there really are three: 1, -1, -1.
        let half = M3::from_rotation(Q::from_axis_angle(V3::new(0.0, 0.0, 1.0), std::f64::consts::PI));
        let real = half.real_eigenvalues();
        assert_eq!(real.len(), 3, "a half-turn should keep three real eigenvalues: {real:?}");
        assert!(close(real[0], 1.0, 1e-7), "{real:?}");
        assert!(close(real[1], -1.0, 1e-7) && close(real[2], -1.0, 1e-7), "{real:?}");
    }

    /// The two things [`M3::is_rotation`] has to tell apart. A mirror is
    /// orthogonal too, and gets an eigenvalue of -1 where a rotation gets +1;
    /// taking one for the other turns backface culling inside out.
    #[test]
    fn a_mirror_is_not_a_rotation_however_orthogonal_it_is() {
        let flip = M3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]]);
        let i = flip.transpose().mul(&flip);
        assert!(close(i.off_diagonal_norm(), 0.0, 1e-12), "the mirror is not even orthogonal");
        assert!(close(flip.det(), -1.0, 1e-12));
        assert!(!flip.is_rotation(1e-9), "a reflection passed as a rotation");
        assert!(flip.rotation_axis_angle().is_none(), "a reflection was given an axis");

        let shear = M3([[1.0, 0.4, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert!(!shear.is_rotation(1e-9), "a shear passed as a rotation");

        let r = M3::from_rotation(Q::from_axis_angle(V3::new(0.0, 1.0, 0.0), 0.7));
        assert!(r.is_rotation(1e-12));
        assert!(close(r.det(), 1.0, 1e-12));
    }

    /// `det` against hand-worked values, since everything above leans on it.
    #[test]
    fn the_determinant_is_the_volume_it_scales_by() {
        assert!(close(M3::identity().det(), 1.0, 1e-15));
        assert!(close(M3::diag(V3::new(2.0, 3.0, 4.0)).det(), 24.0, 1e-12));
        // A singular matrix: the third row is the first two added.
        let flat = M3([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [5.0, 7.0, 9.0]]);
        assert!(close(flat.det(), 0.0, 1e-12));
        // And then zero really is an eigenvalue of it.
        assert!(flat.real_eigenvalues().iter().any(|l| l.abs() < 1e-9));
    }

    /// The cubic solver against a matrix whose eigenvalues are known by
    /// construction, including the awkward case of a repeated root.
    #[test]
    fn the_characteristic_cubic_finds_roots_that_are_really_there() {
        let d = M3::diag(V3::new(5.0, -2.0, 1.0));
        let got = d.real_eigenvalues();
        assert_eq!(got.len(), 3);
        for (a, b) in got.iter().zip([5.0, 1.0, -2.0]) {
            assert!(close(*a, b, 1e-9), "{got:?}");
        }
        // Repeated roots are where a naive cubic solver loses its footing.
        let rep = M3::diag(V3::new(3.0, 3.0, -1.0));
        let got = rep.real_eigenvalues();
        assert_eq!(got.len(), 3);
        assert!(close(got[0], 3.0, 1e-7) && close(got[1], 3.0, 1e-7) && close(got[2], -1.0, 1e-7), "{got:?}");
        // Every root really is one: det(A - lambda I) = 0.
        for m in [d, rep, M3([[2.0, 1.0, 0.0], [1.0, 3.0, 1.0], [0.0, 1.0, 4.0]])] {
            for l in m.real_eigenvalues() {
                let s = m.add(&M3::identity().scale(-l));
                assert!(s.det().abs() < 1e-7, "lambda = {l} leaves det {}", s.det());
            }
        }
    }

    /// Rotations compose, and so do their angles about a shared axis -- the
    /// cheapest check that `from_rotation` has its columns the right way round
    /// rather than transposed, which is the classic silent error here.
    #[test]
    fn turning_twice_about_one_axis_adds_the_angles() {
        let axis = V3::new(0.2, -0.5, 0.84).unit();
        let a = M3::from_rotation(Q::from_axis_angle(axis, 0.6));
        let b = M3::from_rotation(Q::from_axis_angle(axis, 0.9));
        let (got_axis, got_angle) = a.mul(&b).rotation_axis_angle().unwrap();
        assert!(close(got_angle, 1.5, 1e-9), "0.6 then 0.9 came to {got_angle}");
        assert!(parallel(got_axis, axis, 1e-9));
    }

    /// The definition itself: `A v = lambda v`, for every pair returned.
    #[test]
    fn every_returned_pair_satisfies_the_definition() {
        let m = M3([[4.0, 1.0, 0.5], [1.0, 3.0, -0.2], [0.5, -0.2, 2.0]]);
        let (vals, vecs) = m.symmetric_eigen();
        let l = [vals.x, vals.y, vals.z];
        for k in 0..3 {
            let av = m.mul_v(vecs[k]);
            let lv = vecs[k].scale(l[k]);
            assert!(close_v(av, lv, 1e-9), "pair {k}: {av} != {lv}");
        }
    }

    /// The spectral theorem, in two assertions: real eigenvalues (we only
    /// return reals) and mutually perpendicular eigenvectors.
    #[test]
    fn a_symmetric_matrix_has_perpendicular_eigenvectors() {
        let m = M3([[6.0, 2.0, 1.0], [2.0, 5.0, -1.5], [1.0, -1.5, 4.0]]);
        assert!(m.is_symmetric(1e-12));
        let (_, v) = m.symmetric_eigen();
        for k in 0..3 {
            assert!(close(v[k].norm(), 1.0, 1e-9), "axis {k} is not a unit vector");
        }
        assert!(close(v[0].dot(v[1]), 0.0, 1e-9));
        assert!(close(v[1].dot(v[2]), 0.0, 1e-9));
        assert!(close(v[0].dot(v[2]), 0.0, 1e-9));
    }

    /// A diagonal matrix is already decomposed: its eigenvalues are the
    /// diagonal and its eigenvectors the coordinate axes.
    #[test]
    fn a_diagonal_matrix_decomposes_to_itself() {
        let (vals, vecs) = M3::diag(V3::new(2.0, 9.0, 5.0)).symmetric_eigen();
        assert!(close_v(vals, V3::new(9.0, 5.0, 2.0), 1e-12), "not sorted: {vals}");
        assert!(parallel(vecs[0], V3::Y, 1e-9));
        assert!(parallel(vecs[1], V3::Z, 1e-9));
        assert!(parallel(vecs[2], V3::X, 1e-9));
    }

    /// `A = V L V^T` — the decomposition really does rebuild the matrix.
    #[test]
    fn the_decomposition_reconstructs_the_matrix() {
        let m = M3([[3.0, -1.0, 0.7], [-1.0, 2.0, 0.4], [0.7, 0.4, 5.0]]);
        let (vals, vecs) = m.symmetric_eigen();
        let mut rebuilt = M3::ZERO;
        let l = [vals.x, vals.y, vals.z];
        for k in 0..3 {
            rebuilt = rebuilt.add(&M3::outer(vecs[k]).scale(l[k]));
        }
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(rebuilt.0[i][j], m.0[i][j], 1e-9), "({i},{j})");
            }
        }
    }

    /// The trace is the sum of the eigenvalues - a cheap independent check.
    #[test]
    fn the_trace_equals_the_sum_of_eigenvalues() {
        let m = M3([[4.0, 1.0, 0.5], [1.0, 3.0, -0.2], [0.5, -0.2, 2.0]]);
        let (v, _) = m.symmetric_eigen();
        assert!(close(m.trace(), v.x + v.y + v.z, 1e-9));
    }

    /// Power iteration converges on the LARGEST eigenvalue, and Jacobi agrees.
    #[test]
    fn power_iteration_finds_the_dominant_pair() {
        let m = M3([[5.0, 1.0, 0.0], [1.0, 2.0, 0.5], [0.0, 0.5, 1.0]]);
        let (lambda, v) = m.power_iteration(400);
        let (vals, vecs) = m.symmetric_eigen();
        assert!(close(lambda, vals.x, 1e-8), "{lambda} vs {}", vals.x);
        assert!(parallel(v, vecs[0], 1e-6));
    }

    /// ★ `A^n v = lambda^n v`: the eigenvalue is the growth factor, which is
    /// the same `|z| < 1 / = 1 / > 1` rule as the complex spiral, the damped
    /// oscillator, and integrator stability.
    #[test]
    fn the_eigenvalue_is_the_growth_rate_of_repeated_application() {
        let m = M3::diag(V3::new(0.5, 1.0, 1.5));
        for (start, lambda) in [(V3::X, 0.5f64), (V3::Y, 1.0), (V3::Z, 1.5)] {
            let mut v = start;
            for _ in 0..20 {
                v = m.mul_v(v);
            }
            assert!(close(v.norm(), lambda.powi(20), 1e-6), "lambda = {lambda}");
        }
        // and the qualitative rule
        let decay = m.mul_v(V3::X).norm() < 1.0;
        let hold = close(m.mul_v(V3::Y).norm(), 1.0, 1e-12);
        let grow = m.mul_v(V3::Z).norm() > 1.0;
        assert!(decay && hold && grow);
    }

    /// Covariance of a known cloud: independent axes give a diagonal matrix
    /// whose entries are the per-axis variances.
    #[test]
    fn covariance_measures_spread_per_axis() {
        let mut pts = Vec::new();
        for k in -50..=50 {
            let t = k as f64 / 50.0;
            pts.push(V3::new(t * 4.0, t * 1.0, 0.0));
        }
        let (mean, c) = covariance(&pts);
        assert!(close_v(mean, V3::ZERO, 1e-12));
        // x spreads four times as far as y, so its variance is 16x
        assert!(close(c.0[0][0] / c.0[1][1], 16.0, 1e-9));
        assert!(close(c.0[2][2], 0.0, 1e-12), "no spread in z");
        assert!(c.is_symmetric(1e-12));
    }

    /// ★ PCA finds the true axis of an elongated, arbitrarily rotated cloud.
    #[test]
    fn pca_recovers_the_direction_a_cloud_is_stretched_along() {
        use crate::quat::Q;
        let q = Q::from_axis_angle(V3::new(0.4, 1.0, -0.3), 0.9);
        let long = q.rotate(V3::X);
        let mid = q.rotate(V3::Y);

        let mut pts = Vec::new();
        let mut seed = 12345u64;
        let mut rnd = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 33) as f64 / (1u64 << 31) as f64 - 0.5
        };
        for _ in 0..3000 {
            // 10 long, 3 wide, 1 thin - then rotated
            let p = V3::new(rnd() * 10.0, rnd() * 3.0, rnd() * 1.0);
            pts.push(q.rotate(p) + V3::new(7.0, -2.0, 4.0));
        }

        let r = pca(&pts);
        assert!(close_v(r.mean, V3::new(7.0, -2.0, 4.0), 0.2), "mean {}", r.mean);
        assert!(parallel(r.axes[0], long, 0.05), "long axis wrong");
        assert!(parallel(r.axes[1], mid, 0.05), "middle axis wrong");
        // variances should be ordered like the squared extents: 100 : 9 : 1
        assert!(r.variance.x > r.variance.y && r.variance.y > r.variance.z);
        assert!(close(r.variance.x / r.variance.y, 100.0 / 9.0, 1.5));
        assert!(r.explained(1) > 0.85, "explained {}", r.explained(1));
        assert!(r.explained(2) > 0.98);
    }

    /// An isotropic cloud has no preferred direction, and PCA must say so
    /// rather than inventing one.
    #[test]
    fn an_isotropic_cloud_has_no_dominant_axis() {
        let mut pts = Vec::new();
        let mut seed = 999u64;
        let mut rnd = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 33) as f64 / (1u64 << 31) as f64 - 0.5
        };
        for _ in 0..4000 {
            pts.push(V3::new(rnd(), rnd(), rnd()));
        }
        let r = pca(&pts);
        assert!(
            r.variance.x / r.variance.z < 1.25,
            "spurious anisotropy {:?}",
            r.variance
        );
        assert!(r.explained(1) < 0.45);
    }

    /// Projecting into the PCA frame and back must be lossless - it is a
    /// rotation, nothing more.
    #[test]
    fn projection_into_the_pca_frame_is_reversible() {
        let pts: Vec<V3> = (0..200)
            .map(|k| {
                let t = k as f64 * 0.1;
                V3::new(t.cos() * 3.0, t.sin(), t * 0.2)
            })
            .collect();
        let r = pca(&pts);
        for &p in &pts {
            assert!(close_v(r.unproject(r.project(p)), p, 1e-9));
        }
    }

    /// ★ The graphics payoff: an oriented box around a rotated, elongated
    /// cloud is far tighter than an axis-aligned one. Same decomposition, and
    /// the reason it is worth doing.
    #[test]
    fn an_oriented_box_beats_an_axis_aligned_one() {
        use crate::quat::Q;
        let q = Q::from_axis_angle(V3::new(1.0, 1.0, 0.0), 0.7);
        let pts: Vec<V3> = (-60..=60)
            .flat_map(|i| {
                (-6..=6).map(move |j| {
                    q.rotate(V3::new(i as f64 * 0.1, j as f64 * 0.02, 0.0))
                })
            })
            .collect();

        let r = pca(&pts);
        let (obb, _) = oriented_bounds(&pts, &r);
        let (aabb, _) = axis_aligned_bounds(&pts);
        let vol = |h: V3| 8.0 * h.x * h.y * h.z;
        assert!(
            vol(obb) < vol(aabb) * 0.5,
            "OBB {:.4} should be far under AABB {:.4}",
            vol(obb),
            vol(aabb)
        );
    }

    /// ★★ The fusion the curriculum promised: the inertia tensor from
    /// `body3.rs` is a symmetric matrix, so its eigenvectors ARE the principal
    /// axes Euler's equations are written in — and the eigenvalues are the
    /// moments of inertia. The same decomposition that reduces a dataset also
    /// tells a tumbling box which way it can spin cleanly.
    #[test]
    fn the_inertia_tensor_decomposes_into_the_principal_axes() {
        use crate::body3::Body3;
        use crate::quat::Q;

        let body = Body3::box_body(V3::new(1.0, 3.0, 5.0), 2.0);
        // express that diagonal tensor in some rotated frame, as it would
        // appear if the box were not aligned with the world
        let q = Q::from_axis_angle(V3::new(0.2, -1.0, 0.6), 1.1);
        let r = M3([
            [q.rotate(V3::X).x, q.rotate(V3::Y).x, q.rotate(V3::Z).x],
            [q.rotate(V3::X).y, q.rotate(V3::Y).y, q.rotate(V3::Z).y],
            [q.rotate(V3::X).z, q.rotate(V3::Y).z, q.rotate(V3::Z).z],
        ]);
        let world_i = r.mul(&M3::diag(body.inertia)).mul(&r.transpose());
        assert!(world_i.is_symmetric(1e-9), "an inertia tensor is symmetric");

        let (vals, vecs) = world_i.symmetric_eigen();
        // the eigenvalues are the moments of inertia, largest first
        let mut want = [body.inertia.x, body.inertia.y, body.inertia.z];
        want.sort_by(|a, b| b.partial_cmp(a).unwrap());
        assert!(close(vals.x, want[0], 1e-8));
        assert!(close(vals.y, want[1], 1e-8));
        assert!(close(vals.z, want[2], 1e-8));
        // and the eigenvectors are the body's own axes, back in world space
        assert!(parallel(vecs[0], q.rotate(V3::X), 1e-6), "largest moment axis");
        assert!(parallel(vecs[2], q.rotate(V3::Z), 1e-6), "smallest moment axis");
    }

    /// Power iteration is not magic: when two eigenvalues are equal there is
    /// no dominant direction to converge on, and it should not pretend.
    #[test]
    fn power_iteration_cannot_separate_equal_eigenvalues() {
        let m = M3::diag(V3::new(3.0, 3.0, 1.0));
        let (lambda, v) = m.power_iteration(500);
        assert!(close(lambda, 3.0, 1e-9), "the VALUE is still right");
        // ...but the vector is just some combination in the degenerate plane
        assert!(close(v.z, 0.0, 1e-6), "should lie in the x-y eigenplane");
    }
}
