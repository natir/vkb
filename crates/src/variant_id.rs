//! All variant identification computation.

/* std use */

/* crate use */
use uuid;

/* module declaration */

/* project use */
use crate::error;

/* public reexport */

#[derive(
    std::fmt::Debug, std::clone::Clone, std::marker::Copy, strum::EnumString, strum::Display,
)]
pub enum VariantClass {
    #[strum(serialize = "single_nucleotide_polymorphism")]
    SNP = 0,
    #[strum(serialize = "small_insertion")]
    SINS = 57,
    #[strum(serialize = "small_deletion")]
    SDEL = 58,
    #[strum(serialize = "insertion")]
    INS = 59,
    #[strum(serialize = "deletion")]
    DEL = 60,
    #[strum(serialize = "inversion")]
    INV = 61,
    #[strum(serialize = "duplication")]
    DUP = 62,
    #[strum(serialize = "translocation")]
    TRS = 63,
    #[strum(serialize = "break_end")]
    BND = 64,
}

#[derive(
    std::fmt::Debug,
    std::clone::Clone,
    serde::Deserialize,
    serde::Serialize,
    std::default::Default,
    strum::Display,
)]
#[cfg_attr(feature = "bin", derive(clap::ValueEnum))]
pub enum VariantId {
    #[strum(serialize = "uuid3")]
    Uuid3,
    #[strum(serialize = "uuid5")]
    Uuid5,
    #[default]
    #[strum(serialize = "vkb-id")]
    VkbId,
}

impl VariantId {
    pub fn compute_id(
        &self,
        variant_info: (&str, i64, i64, &str, &str, VariantClass),
        ref_name2offset: Option<&std::collections::HashMap<String, u64, rustc_hash::FxBuildHasher>>,
    ) -> error::Result<uuid::Uuid> {
        match (&self, ref_name2offset) {
            (VariantId::Uuid3, _) => Ok(uuid::Uuid::new_v3(
                &uuid::Uuid::NAMESPACE_OID,
                &format!(
                    "{chr}:{start}-{end}-{ref_seq}-{alt_seq}-{class}",
                    chr = variant_info.0,
                    start = variant_info.1,
                    end = variant_info.2,
                    ref_seq = variant_info.3,
                    alt_seq = variant_info.4,
                    class = variant_info.5
                )
                .into_bytes(),
            )),
            (VariantId::Uuid5, _) => Ok(uuid::Uuid::new_v5(
                &uuid::Uuid::NAMESPACE_OID,
                &format!(
                    "{chr}:{start}-{end}-{ref_seq}-{alt_seq}-{class}",
                    chr = variant_info.0,
                    start = variant_info.1,
                    end = variant_info.2,
                    ref_seq = variant_info.3,
                    alt_seq = variant_info.4,
                    class = variant_info.5
                )
                .into_bytes(),
            )),
            (VariantId::VkbId, Some(ref2offset)) => {
                // 32 bits for position
                // 6 bits for len(reference)
                // 90 bits for alternative sequence minus first base
                //
                // long variant:
                // - 57 -> SINS
                // - 58 -> SDEL
                // - 59 -> INS
                // - 60 -> DEL
                // - 61 -> INV
                // - 62 -> DUP
                // - 63 -> TRS
                // - 64 -> BND

                let vkb_id = match variant_info.5 {
                    VariantClass::SNP | VariantClass::SINS | VariantClass::SDEL
                        if variant_info.4.len() - 1 <= 45 =>
                    {
                        let mut id = 0;
                        id ^= (((ref2offset.get(variant_info.0).ok_or(
                            error::Error::VkbIdMissingRefName {
                                chr: variant_info.0.to_string(),
                            },
                        ))? + variant_info.1 as u64) as u128)
                            << (90 + 6);
                        id ^= (variant_info.3.len() as u128) << 90;
                        id ^= seq2bit(&variant_info.4.as_bytes()[1..]);

                        id
                    }
                    class => {
                        ((variant_info.1 as u128) << (96 + 5))
                            ^ ((class as u128) << 96)
                            ^ variant_info.2 as u128
                    }
                };

                Ok(uuid::Uuid::from_u128(vkb_id))
            }
            (VariantId::VkbId, None) => {
                anyhow::bail!(error::Error::VkbIdNeedReference)
            }
        }
    }
}

#[inline(always)]
fn nuc2bit(nuc: u8) -> u128 {
    (nuc as u128 >> 1) & 0b11
}

#[inline(always)]
fn seq2bit(seq: &[u8]) -> u128 {
    let mut two_bit = 0;

    for nuc in seq {
        two_bit <<= 2;
        two_bit |= nuc2bit(*nuc)
    }

    two_bit
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
    use super::*;

    #[test]
    fn seq2bit_() {
        assert_eq!(
            seq2bit(b"TCCGATTGTACTTCCGTTTGAGCCTATAGGAGCCCTGATCAGAGGCTTA"),
	    0b10010111001010111000011010010111101010110011010110001000111100110101011011001001001100111101101000
        );
    }

    #[test]
    fn uuid3() -> error::Result<()> {
        let uuid =
            VariantId::Uuid3.compute_id(("chr1", 0, 1, "A", "T", VariantClass::SNP), None)?;

        assert_eq!(
            uuid.hyphenated().to_string(),
            "fe07d5d8-b365-3187-b0ee-7cd44f167062"
        );

        Ok(())
    }

    #[test]
    fn uui5() -> error::Result<()> {
        let uuid =
            VariantId::Uuid5.compute_id(("chr1", 0, 1, "A", "T", VariantClass::SNP), None)?;

        assert_eq!(
            uuid.hyphenated().to_string(),
            "5a1a1504-d0a6-53b3-9d75-4642d6439f4c"
        );

        Ok(())
    }

    #[test]
    fn vkbid() -> error::Result<()> {
        let mut ref2offset = rustc_hash::FxHashMap::default();

        ref2offset.insert("chr1".to_string(), 0);
        ref2offset.insert("chr2".to_string(), 16384);
        ref2offset.insert("chr3".to_string(), 24576);
        ref2offset.insert("chr4".to_string(), 28672);
        ref2offset.insert("chr5".to_string(), 30720);

        let uuid = VariantId::VkbId.compute_id(
            ("chr3", 512, 513, "A", "T", VariantClass::SNP),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "00006200-0400-0000-0000-000000000000"
        );

        // Small insertion where value could be write in 2bits
        let uuid = VariantId::VkbId.compute_id(
            (
                "chr3",
                512,
                513,
                "A",
                "GGCCTCGTATTGCTGTGGATCGAATCCCAGTATTGGGTTAAGAATC",
                VariantClass::SINS,
            ),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "00006200-0759-e2b6-ef27-09538afe8309"
        );

        // Small insertion where value could not be write in 2bits
        let uuid = VariantId::VkbId.compute_id(
            (
                "chr3",
                512,
                513,
                "A",
                "CTCAGCAGCGCCGGCCCTGGAGGGTAGGATACCTGTGGTGGTCGTTC",
                VariantClass::SINS,
            ),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "00004039-0000-0000-0000-000000000201"
        );

        let uuid = VariantId::VkbId.compute_id(
            ("chr4", 900, 1900, "A", "T", VariantClass::INS),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "000070bb-0000-0000-0000-00000000076c"
        );

        let uuid = VariantId::VkbId.compute_id(
            ("chr4", 900, 1900, "A", "T", VariantClass::DEL),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "000070bc-0000-0000-0000-00000000076c"
        );

        let uuid = VariantId::VkbId.compute_id(
            ("chr4", 900, 1900, "A", "T", VariantClass::INV),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "000070bd-0000-0000-0000-00000000076c"
        );

        let uuid = VariantId::VkbId.compute_id(
            ("chr4", 900, 1900, "A", "T", VariantClass::DUP),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "000070be-0000-0000-0000-00000000076c"
        );

        let uuid = VariantId::VkbId.compute_id(
            ("chr4", 900, 1900, "A", "T", VariantClass::TRS),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "000070bf-0000-0000-0000-00000000076c"
        );

        let uuid = VariantId::VkbId.compute_id(
            ("chr4", 900, 1900, "A", "T", VariantClass::BND),
            Some(&ref2offset),
        )?;
        assert_eq!(
            uuid.hyphenated().to_string(),
            "000070c0-0000-0000-0000-00000000076c"
        );

        Ok(())
    }
}
