use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Si {
    mass: i8,                      // 0
    time: i8,                      // 1
    length: i8,                    // 2
    aos: i8,                       // 3
    electric_current: i8,          // 4
    thermodynamic_temperature: i8, // 5
    luminous_intensity: i8,        // 6
}

impl Si {
    pub fn mass() -> Self {
        Self {
            mass: 1,
            ..Default::default()
        }
    }

    pub fn time() -> Self {
        Self {
            time: 1,
            ..Default::default()
        }
    }

    pub fn length() -> Self {
        Self {
            length: 1,
            ..Default::default()
        }
    }

    pub fn tt() -> Self {
        Self {
            thermodynamic_temperature: 1,
            ..Default::default()
        }
    }

    pub fn aos() -> Self {
        Self {
            aos: 1,
            ..Default::default()
        }
    }

    pub fn li() -> Self {
        Self {
            luminous_intensity: 1,
            ..Default::default()
        }
    }

    pub fn ec() -> Self {
        Self {
            electric_current: 1,
            ..Default::default()
        }
    }
}

impl Si {
    pub fn is_unitless(&self) -> bool {
        *self == Si::default()
    }

    pub fn as_array(self) -> [i8; 7] {
        [
            self.mass,
            self.time,
            self.length,
            self.aos,
            self.electric_current,
            self.thermodynamic_temperature,
            self.luminous_intensity,
        ]
    }
}

pub fn from_array_unit(array: [i8; 7]) -> Si {
    Si {
        mass: array[0],
        time: array[1],
        length: array[2],
        aos: array[3],
        electric_current: array[4],
        thermodynamic_temperature: array[5],
        luminous_intensity: array[6],
    }
}

impl Default for Si {
    fn default() -> Self {
        Self {
            mass: 0,
            time: 0,
            length: 0,
            aos: 0,
            electric_current: 0,
            thermodynamic_temperature: 0,
            luminous_intensity: 0,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Units {
    pub si: Si,
    pub scale: f64,
    pub value: Option<f64>,
}

impl Units {
    pub fn from(si: Si, scale: f64, value: Option<f64>) -> Self {
        Self { si, scale, value }
    }

    pub fn none() -> Self {
        Self {
            si: Si::default(),
            scale: 1.0,
            value: None,
        }
    }

    pub fn err_unitless(self, line: u32) -> CosmoResult<Units> {
        if self.si.is_unitless() {
            return Err(Parse(ParseErr::Unexpected {
                at: line as usize,
                message: "an unit can not be a pure constant!".to_string(),
            }));
        }

        Ok(self)
    }
}

impl std::ops::Mul for Units {
    type Output = Units;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut array: [i8; 7] = [0, 0, 0, 0, 0, 0, 0];
        let mut counter: usize = 0;

        for (i, a) in self.si.as_array().iter().zip(rhs.si.as_array()) {
            array[counter] = *i + a;
            counter += 1;
        }

        let unit = from_array_unit(array);

        let mut value = None;
        if let (Some(v1), Some(v2)) = (self.value, rhs.value) {
            value = Some(v1 * v2);
        }

        Units::from(unit, self.scale * rhs.scale, value)
    }
}

impl std::ops::Div for Units {
    type Output = Units;

    fn div(self, rhs: Self) -> Self::Output {
        let mut array: [i8; 7] = [0, 0, 0, 0, 0, 0, 0];
        let mut counter: usize = 0;

        for (i, a) in self.si.as_array().iter().zip(rhs.si.as_array()) {
            array[counter] = *i - a;
            counter += 1;
        }

        let unit = from_array_unit(array);

        let mut value = None;
        if let (Some(v1), Some(v2)) = (self.value, rhs.value) {
            value = Some(v1 / v2);
        }

        Units::from(unit, self.scale / rhs.scale, value)
    }
}

impl std::ops::Neg for Units {
    type Output = Units;

    fn neg(mut self) -> Self::Output {
        if let Some(v) = self.value {
            self.value = Some(-v)
        }

        Units::from(self.si, self.scale, self.value)
    }
}

impl std::ops::Add for Units {
    type Output = Units;

    fn add(self, rhs: Self) -> Self::Output {
        let mut value: Option<f64> = None;
        if let (Some(v1), Some(v2)) = (self.value, rhs.value) {
            value = Some(v1 + v2);
        }

        Units::from(self.si, self.scale, value)
    }
}

impl std::ops::Sub for Units {
    type Output = Units;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut value: Option<f64> = None;
        if let (Some(v1), Some(v2)) = (self.value, rhs.value) {
            value = Some(v1 - v2);
        }

        Units::from(self.si, self.scale, value)
    }
}

pub fn to_unit(line: usize, identifier: &str) -> CosmoResult<(Si, f64)> {
    let result = match identifier {
        // base unit for mass
        "kg" | "kilograms" => (Si::mass(), 1.0),
        "g" | "grams" => (Si::mass(), 0.001),

        // base unit for time
        "s" | "seconds" => (Si::time(), 1.0),
        "min" | "minutes" => (Si::time(), 60.0),
        "h" | "hours" => (Si::time(), 3600.0),

        // base unit for length
        "m" | "meters" => (Si::length(), 1.0),
        "cm" | "centimeters" => (Si::length(), 0.01),
        "km" | "kilometers" => (Si::length(), 1000.0),

        // base unit for tT
        "k" | "kelvin" => (Si::tt(), 1.0),

        // base unit for aos
        "mol" | "mole" => (Si::aos(), 1.0),

        // base unit for li
        "cd" | "candela" => (Si::li(), 1.0),

        // base unit for ec
        "A" | "ampere" => (Si::ec(), 1.0),

        _ => {
            return Err(CosmoErr::Hir(HirErr::Unrecognized {
                message: format!("the identifier '{}' is unrecognized as a unit!", identifier),
                line,
            }));
        }
    };

    Ok(result)
}

pub fn from_unit(unit: Units) -> String {
    let result = match (unit.si, unit.scale) {
        x if x.0 == Si::mass() && x.1 == 1.0 => "Kilograms",
        x if x.0 == Si::mass() && x.1 == 1000.0 => "Grams",

        x if x.0 == Si::time() && x.1 == 1.0 => "Seconds",
        x if x.0 == Si::time() && x.1 == 60.0 => "Minutes",
        x if x.0 == Si::time() && x.1 == 3600.0 => "Hours",

        x if x.0 == Si::length() && x.1 == 1.0 => "Meters",
        x if x.0 == Si::length() && x.1 == 0.01 => "Centimeters",
        x if x.0 == Si::length() && x.1 == 1000.0 => "Kilometers",

        x if x.0 == Si::ec() && x.1 == 1.0 => "Ampere",
        x if x.0 == Si::aos() && x.1 == 1.0 => "Mole",
        x if x.0 == Si::tt() && x.1 == 1.0 => "Kelvin",
        x if x.0 == Si::li() && x.1 == 1.0 => "Candela",

        x if x.0 == Si::default() && x.1 == 1.0 => "Number",

        _ => &format!("{:?} {}", unit.si, unit.scale),
    };

    result.to_string()
}

impl Parser {
    pub fn value_unit(&self, value: f64, mut units: Units, op: &TokenType) -> CosmoResult<Units> {
        if value.fract() != 0.0 {
            return Err(Parse(ParseErr::Unexpected {
                at: self.pointers.current.line as usize,

                message: format!(
                    "the number '{}' must be whole number and not a fraction",
                    value
                ),
            }));
        }

        let mut array: [i8; 7] = units.si.as_array();

        for i in 0..array.len() {
            let iv = array[i as usize];

            match op {
                TokenType::Caret => array[i as usize] = iv * value as i8,
                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: self.pointers.current.line as usize,
                        token: *op,
                    }));
                }
            }
        }

        units.si = from_array_unit(array);
        units.scale = units.scale.powf(value);

        Ok(units)
    }

    pub fn unit_number(&mut self) -> CosmoResult<Units> {
        let v = self
            .pointers
            .current
            .lexeme
            .trim()
            .parse::<f64>()
            .ok()
            .ok_or_else(|| {
                CosmoErr::Parse(ParseErr::Unexpected {
                    at: self.pointers.current.line as usize,
                    message: format!(
                        "Couldn't parse the lexeme into a number -> '{}' ",
                        self.pointers.current.lexeme
                    ),
                })
            })?;

        let units = Units::from(Si::default(), 1.0, Some(v));
        Ok(units)
    }

    pub fn normal_ops(
        &self,
        n1: Option<f64>,
        op: &TokenType,
        n2: Option<f64>,
    ) -> CosmoResult<Option<f64>> {
        let mut results = None;

        if let (Some(n1), Some(n2)) = (n1, n2) {
            let result = match op {
                TokenType::Plus => n1 + n2,
                TokenType::Minus => n1 - n2,
                TokenType::Slash => n1 / n2,
                TokenType::Asterisk => n1 * n2,
                TokenType::Caret => n1.powf(n2),

                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: self.pointers.current.line as usize,
                        token: *op,
                    }));
                }
            };

            results = Some(result)
        }

        Ok(results)
    }

    pub fn check_op(&self, u1: Units, op: TokenType, u2: Units) -> CosmoResult<()> {
        if matches!(op, TokenType::Plus | TokenType::Minus)
            && (u1.si != u2.si || u1.scale != u2.scale)
        {
            return Err(Parse(ParseErr::Illegal {
                message: format!(
                    "the operation '{} {} {}' is physically illegal!",
                    from_unit(u1),
                    op.to_string(),
                    from_unit(u2)
                ),
                line: self.pointers.current.line as usize,
            }));
        }

        Ok(())
    }
}
