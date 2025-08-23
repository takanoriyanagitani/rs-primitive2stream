pub use futures;

use std::io;

use futures::Stream;
use futures::StreamExt;

use async_stream::try_stream;

use tokio::io::AsyncReadExt;

pub fn reader2stream<R, F, T, const N: usize>(
    mut rdr: R,
    buf2item: F,
) -> impl Stream<Item = Result<T, io::Error>>
where
    R: tokio::io::AsyncRead + Unpin,
    F: Fn([u8; N]) -> T,
{
    let mut buf = [0u8; N];
    let strm = try_stream! {
        loop {
            let re = rdr.read_exact(&mut buf);
            let r: Result<_, _> = re.await;
            let mapd: Result<T, _> = r.map(|_| buf2item(buf));
            let val: T = mapd?;
            yield val;
        }
    };
    strm.take_while(|rslt: &Result<T, io::Error>| match rslt {
        Ok(_) => futures::future::ready(true),
        Err(e) => match e.kind() {
            io::ErrorKind::UnexpectedEof => futures::future::ready(false),
            _ => futures::future::ready(true),
        },
    })
}

macro_rules! rdr2strm {
    ($fname: ident, $tname: ty, $tsize: literal, $buf2itm: expr) => {
        pub fn $fname<R>(rdr: R) -> impl Stream<Item = Result<$tname, io::Error>>
        where
            R: tokio::io::AsyncRead + Unpin,
        {
            reader2stream::<R, _, $tname, $tsize>(rdr, $buf2itm)
        }
    };
}

rdr2strm!(reader2stream_words_le, u16, 2, u16::from_le_bytes);
rdr2strm!(reader2stream_words_be, u16, 2, u16::from_be_bytes);
rdr2strm!(reader2stream_dwords_le, u32, 4, u32::from_le_bytes);
rdr2strm!(reader2stream_dwords_be, u32, 4, u32::from_be_bytes);
rdr2strm!(reader2stream_qwords_le, u64, 8, u64::from_le_bytes);
rdr2strm!(reader2stream_qwords_be, u64, 8, u64::from_be_bytes);
rdr2strm!(reader2stream_dqwords_le, u128, 16, u128::from_le_bytes);
rdr2strm!(reader2stream_dqwords_be, u128, 16, u128::from_be_bytes);
