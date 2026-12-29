use base64ct::{Base64, Encoding};
use smol_str::SmolStr;

pub struct EncodeError;

pub fn encode_smolstr(input: &[u8]) -> Result<SmolStr, EncodeError> {
    let len = Base64::encoded_len(input);
    match len {
        0 if input.len() == 0 => Ok(SmolStr::default()),
        0 => Err(EncodeError),
        len => {
            let output = if len < 2049 {
                &mut [0u8; 2048]
            } else {
                &mut vec![0u8; len][..]
            };
            Base64::encode(input, output)
                .map(SmolStr::from)
                .map_err(|_| EncodeError)
        }
    }
}

pub struct DecodeError;

#[inline]
pub fn decode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], DecodeError> {
    Base64::decode(input, output).map_err(|_| DecodeError)
}

pub fn decode_vec(input: &[u8]) -> Result<Vec<u8>, DecodeError> {
    let mut output = vec![0u8; input.len() * 3 / 4 + 4];
    let len = decode(input, &mut output[..])?.len();
    output.truncate(len);
    Ok(output)
}
