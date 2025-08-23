use std::io;

use std::process::ExitCode;

use rs_primitive2stream::futures;

use futures::TryStreamExt;

async fn sub() -> Result<(), io::Error> {
    let rdr = tokio::io::stdin();
    let br = tokio::io::BufReader::new(rdr);
    let strm = rs_primitive2stream::reader2stream_dwords_le(br);
    strm.try_for_each(|val: u32| async move {
        println!("{val}");
        Ok(())
    })
    .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match sub().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
