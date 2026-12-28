use base64ct::{Base64, Encoding};
use smol_str::SmolStr;

pub struct EncodeError;

pub fn encode_smolstr(input: impl AsRef<[u8]>) -> Result<SmolStr, EncodeError> {
    let input = input.as_ref();
    let len = Base64::encoded_len(input);

    if len < 2049 {
        let mut output = [0u8; 2048];
        encode_inner(input, &mut output).map(SmolStr::new)
    } else {
        let mut output = vec![0u8; len];
        encode_inner(input, &mut output).map(SmolStr::new)
    }
}

#[inline]
fn encode_inner<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a str, EncodeError> {
    Base64::encode(input, output).map_err(|_| EncodeError)
}

pub struct DecodeError;

pub fn decode_vec(input: impl AsRef<[u8]>) -> Result<Vec<u8>, DecodeError> {
    let input = input.as_ref();
    let mut output = Vec::with_capacity(input.len());
    let len = decode_inner(input, &mut output[..])?.len();
    output.truncate(len);
    Ok(output)
}

#[inline]
fn decode_inner<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], DecodeError> {
    Base64::decode(input, output).map_err(|_| DecodeError)
}
