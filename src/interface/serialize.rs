#[cfg(feature = "json")]
pub use json::*;
#[cfg(feature = "json")]
mod json {
    use std::io::Write;

    use serde::{Serialize, de::DeserializeOwned};
    use smol_str::{SmolStr, ToSmolStr};

    use crate::uformat_smolstr;

    pub trait JSONSerialize
    where
        Self: Serialize,
    {
        fn write_json<W: Write>(&self, writer: &mut W) -> Result<(), SmolStr> {
            serde_json::to_writer(writer, self).map_err(|e| {
                uformat_smolstr!("Serialization (json) failed: {}", e.to_smolstr().as_str())
            })
        }

        fn to_json(&self) -> Result<Vec<u8>, SmolStr> {
            let mut buffer = Vec::with_capacity(8192);
            self.write_json(&mut buffer)?;
            Ok(buffer)
        }
    }

    pub trait JSONDeserialize
    where
        Self: DeserializeOwned,
    {
        fn try_from_json(json: &[u8]) -> Result<Self, SmolStr> {
            serde_json::from_slice::<Self>(json).map_err(|e| {
                uformat_smolstr!("Deserialization (json) failed: {}", e.to_smolstr().as_str())
            })
        }
    }

    impl<E> JSONSerialize for E where E: Serialize {}
    impl<E> JSONDeserialize for E where E: DeserializeOwned {}
}

#[cfg(feature = "postcard")]
pub use postcard::*;
#[cfg(feature = "postcard")]
mod postcard {
    use std::io::Write;

    use postcard::{ser_flavors::Flavor, serialize_with_flavor};
    use serde::{Serialize, de::DeserializeOwned};
    use smol_str::{SmolStr, ToSmolStr};

    use crate::{base64, uformat_smolstr};

    struct PostcardWriteStorage<'a, W> {
        writer: &'a mut W,
    }

    impl<W> Flavor for PostcardWriteStorage<'_, W>
    where
        W: Write,
    {
        type Output = ();

        fn try_push(&mut self, data: u8) -> postcard::Result<()> {
            self.try_extend(&[data])
        }

        fn finalize(self) -> postcard::Result<Self::Output> {
            Ok(())
        }

        fn try_extend(&mut self, data: &[u8]) -> postcard::Result<()> {
            match self.writer.write_all(data) {
                Ok(_) => Ok(()),
                Err(_) => Err(postcard::Error::SerializeBufferFull),
            }
        }
    }

    pub trait PostcardSerialize
    where
        Self: Serialize,
    {
        fn write_postcard<W: Write>(&self, writer: &mut W) -> Result<(), SmolStr> {
            let storage = PostcardWriteStorage { writer };
            serialize_with_flavor(self, storage).map_err(|e| {
                uformat_smolstr!(
                    "Serialization (postcard) failed: {}",
                    e.to_smolstr().as_str()
                )
            })
        }

        fn to_postcard(&self) -> Result<Vec<u8>, SmolStr> {
            let mut buffer = Vec::with_capacity(4096);
            self.write_postcard(&mut buffer)?;
            Ok(buffer)
        }

        fn to_postcard_base64(&self) -> Result<SmolStr, SmolStr> {
            self.to_postcard().and_then(|postcard| {
                base64::encode_smolstr(&postcard)
                    .map_err(|_| "Serialization (base64 of postcard) failed.".into())
            })
        }
    }

    pub trait PostcardDeserialize
    where
        Self: DeserializeOwned,
    {
        fn try_from_postcard(postcard: &[u8]) -> Result<Self, SmolStr> {
            postcard::from_bytes::<Self>(postcard).map_err(|e| {
                uformat_smolstr!(
                    "Deserialization (postcard) failed: {}",
                    e.to_smolstr().as_str()
                )
            })
        }

        #[inline]
        fn try_from_postcard_base64(base64: impl AsRef<[u8]>) -> Result<Self, SmolStr> {
            let base64 = base64.as_ref();
            try_from_postcard_base64(base64)
        }
    }

    fn try_from_postcard_base64<T>(base64: &[u8]) -> Result<T, SmolStr>
    where
        T: DeserializeOwned,
    {
        let len = base64.len();
        let output = if len < 2049 {
            &mut [0u8; 2048]
        } else {
            &mut vec![0u8; len][..]
        };
        base64::decode(base64, output)
            .map_err(|_| "Deserialization (base64 of postcard) failed.".into())
            .and_then(|postcard| T::try_from_postcard(&postcard))
    }

    impl<E> PostcardSerialize for E where E: Serialize {}
    impl<E> PostcardDeserialize for E where E: DeserializeOwned {}
}
