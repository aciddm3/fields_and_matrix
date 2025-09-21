pub trait Field : Sized{
	fn zero() -> Self;
	fn one() -> Self;
	fn negative(&self) -> Self;
	fn inv(&self) -> Option<Self>;
	fn plus(&self, other: & Self) -> Self;
	fn multiply(&self, other: & Self) -> Self;
	fn minus(&self, other : &Self) -> Self {
		self.plus(&other.negative())
	}
	fn div (&self, other : &Self) -> Option<Self> {
		if let Some(val) = other.inv() {
			Some(self.multiply(&val))
		}
		else {None}
	}
}

impl Field for f32 {
	fn zero() -> Self {
		0.0
	}
	fn one() -> Self {
		1.0
	}
	fn plus(&self, other: & Self) -> Self {
		self + other
	}
	fn multiply(&self, other: & Self) -> Self {
		self * other
	}
	fn negative(&self) -> Self {
		-self
	}
	fn inv(&self) -> Option<Self> {
		if *self == 0.0 {None}
		else { Some(1.0 / self) }
	}
}

impl Field for f64 {
	fn zero() -> Self {
		0.0
	}
	fn one() -> Self {
		1.0
	}
	fn plus(&self, other: & Self) -> Self {
		self + other
	}
	fn multiply(&self, other: & Self) -> Self {
		self * other
	}
	fn negative(&self) -> Self {
		-self
	}
	fn inv(&self) -> Option<Self> {
		if *self == 0.0 {None}
		else { Some(1.0 / self) }
	}
}