// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

/// w31: Obergrenze der Minimumsuche, siehe `find_min_actual`
const MIN_RUNDEN: u32 = 10_000;

pub trait ZeroFinder {
    fn xmin(&self) -> f64;
    fn xmax(&self) -> f64;
    fn tolerance(&self) -> f64;
    fn f(&mut self, x: f64) -> f64;

    fn tolerance_actual_min(&self, x: f64) -> f64 {
        let sqrt_eps = f64::EPSILON.sqrt();
        sqrt_eps * x.abs() + self.tolerance() / 3.0
    }

    /// ZeroFinder.cpp:29 (in C++ private): 2*epsilon*|x| + tolerance/2.
    fn tolerance_actual_zero(&self, x: f64) -> f64 {
        2.0 * f64::EPSILON * x.abs() + self.tolerance() / 2.0
    }

    fn solution_within_tolerance(&mut self, x: f64, tol_act: f64) -> bool {
        let x_minus = x - tol_act;
        if self.xmin() >= x_minus {
            return false;
        }
        let x_plus = x + tol_act;
        if x_plus >= self.xmax() {
            return false;
        }
        let fx = self.f(x);
        if self.f(x_plus) < fx {
            return false;
        }
        if self.f(x_minus) < fx {
            return false;
        }
        true
    }

    fn find_zero(&mut self, xstart: f64) -> f64 {
        let eps = f64::EPSILON;
        let sqrt_eps = eps.sqrt();
        if self.xmin() <= xstart || xstart <= self.xmax() || self.f(xstart) > sqrt_eps {
            return self.find_zero_actual(xstart);
        }
        xstart
    }

    fn find_min(&mut self, xstart: f64) -> f64 {
        if !self.solution_within_tolerance(xstart, self.tolerance_actual_min(xstart)) {
            return self.find_min_actual(xstart);
        }
        xstart
    }

    fn find_zero_actual(&mut self, _xstart: f64) -> f64 {
        let xmin = self.xmin();
        let xmax = self.xmax();
        let _tol = self.tolerance(); // Aufruf bleibt wie C++ (Wert ungenutzt)
        let eps = f64::EPSILON;
        let sqrt_eps = eps.sqrt();

        let mut a = xmin;
        let mut b = xmax;
        let mut c = a;
        let mut fa = self.f(a);
        let mut fb = self.f(b);
        let mut fc = fa;

        let mut b_best;

        loop {
            let prev_step = b - a;

            if fc.abs() < fb.abs() {
                let temp = b;
                a = b;
                b = c;
                c = temp;

                let temp_f = fb;
                fa = fb;
                fb = fc;
                fc = temp_f;

                b_best = false;
            } else {
                b_best = true;
            }

            let tol_act = self.tolerance_actual_zero(b);
            let mut new_step = (c - b) / 2.0;

            if new_step.abs() <= tol_act || fb.abs() < sqrt_eps {
                if !b_best {
                    self.f(b);
                }
                return b;
            }

            if prev_step.abs() >= tol_act && fa.abs() > fb.abs() {
                let cb = c - b;
                let mut p;
                let mut q;
                if a == c {
                    let t1 = fb / fa;
                    p = cb * t1;
                    q = 1.0 - t1;
                } else {
                    q = fa / fc;
                    let t1 = fb / fc;
                    let t2 = fb / fa;
                    p = t2 * (cb * q * (q - t1) - (b - a) * (t1 - 1.0));
                    q = (q - 1.0) * (t1 - 1.0) * (t2 - 1.0);
                }

                if p > 0.0 {
                    q = -q;
                } else {
                    p = -p;
                }

                if p < (0.75 * cb * q - (tol_act * q).abs() / 2.0) && p < (prev_step * q).abs() / 2.0 {
                    new_step = p / q;
                }
            }

            let limit_tolerance = |f_val: &mut f64, ta: f64| {
                if f_val.abs() < ta {
                    *f_val = if *f_val > 0.0 { ta } else { -ta };
                }
            };

            limit_tolerance(&mut new_step, tol_act);

            a = b;
            fa = fb;

            b += new_step;
            fb = self.f(b);

            if (fb > 0.0 && fc > 0.0) || (fb < 0.0 && fc < 0.0) {
                c = a;
                fc = fa;
            }
        }
    }

    fn find_min_actual(&mut self, _xstart: f64) -> f64 {
        let xmin = self.xmin();
        let xmax = self.xmax();
        let r = (3.0 - 5.0f64.sqrt()) / 2.0;

        let mut a = xmin;
        let mut b = xmax;
        let mut x;
        let mut v;
        let mut w;
        let mut fx;
        let mut fv;
        let mut fw;
        let mut x_best = true;

        // Original: assert(tolerance > 0 && b > a); im Android-Release (NDEBUG) aus, es rechnet weiter (w31)

        x = a + r * (b - a);
        w = x;
        v = x;
        let fu_init = self.f(v);
        fx = fu_init;
        fw = fu_init;
        fv = fu_init;

        let limit_tolerance = |f_val: &mut f64, ta: f64| {
            if f_val.abs() < ta {
                *f_val = if *f_val > 0.0 { ta } else { -ta };
            }
        };

        // Abweichung vom Original (w31): mit xmax = NaN oder unendlich (kaputte Luftraumdatei) wird die Abbruchbedingung
        // nie wahr, das Original haengt dort endlos. Eine endende Suche braucht weit weniger Runden und bleibt bitgleich.
        let mut runden = 0u32;
        loop {
            runden += 1;
            if runden > MIN_RUNDEN {
                return x;
            }
            let range = b - a;
            let middle_range = (a + b) / 2.0;
            let tol_act = self.tolerance_actual_min(x);
            let double_tol_act = 2.0 * tol_act;

            if (x - middle_range).abs() + range / 2.0 <= double_tol_act {
                if !x_best {
                    self.f(x);
                }
                return x;
            }

            let mut new_step = r * if x < middle_range { b - x } else { a - x };

            if (x - w).abs() >= tol_act {
                let t = (x - w) * (fx - fv);
                let mut q = (x - v) * (fx - fw);
                let mut p = (x - v) * q - (x - w) * t;
                q = 2.0 * (q - t);
                if q > 0.0 {
                    p = -p;
                } else {
                    q = -q;
                }
                if p.abs() < (new_step * q).abs() && p > q * (a - x + double_tol_act) && p < q * (b - x - double_tol_act) {
                    new_step = p / q;
                    x_best = false;
                } else {
                    x_best = true;
                }
            } else {
                x_best = true;
            }

            limit_tolerance(&mut new_step, tol_act);

            // ZeroFinder.cpp:364-370: t = x + new_step (limit_tolerance hat |new_step| >= tol_act schon erzwungen)
            let u = x + new_step;

            let fu = self.f(u);

            if fu <= fx {
                if u < x {
                    b = x;
                } else {
                    a = x;
                }
                v = w;
                fv = fw;
                w = x;
                fw = fx;
                x = u;
                fx = fu;
            } else {
                if u < x {
                    a = u;
                } else {
                    b = u;
                }
                if fu <= fw || w == x {
                    v = w;
                    fv = fw;
                    w = u;
                    fw = fu;
                } else if fu <= fv || v == x || v == w {
                    v = u;
                    fv = fu;
                }
            }
        }
    }
}
