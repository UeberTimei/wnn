use crate::version;

pub fn run() -> Result<(), String> {
    println!("{}", version::current()?);
    Ok(())
}
