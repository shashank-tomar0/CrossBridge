use std::io::Result;

fn main() -> Result<()> {
    prost_build::compile_protos(&["../../proto/crossbridge.proto"], &["../../proto/"])?;
    Ok(())
}
