enum TempUnit {
    Celsius(f64),
    Fahrenheit(f64),
}
impl Unit {
    fn universal_convert(&self) -> TempUnit {
        match self {
            TempUnit::Celsius(c) =>  TempUnit::Fahrenheit((c * 9 / 5 - 459.67)),
            TempUnit::Fahrenheit(f) => TempUnit::Celsius(((f - 32) * 5 / 9)),
        }
    }

fn main() {
        
}