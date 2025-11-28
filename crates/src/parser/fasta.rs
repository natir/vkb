//! Fasta parsing

/* std use */

/* crate use */
use bstr::ByteSlice;

use bstr::io::BufReadExt as _;

/* project use */
use crate::error;

pub fn fasta_path2ref_offset<P, Q>(fasta_path: P, ref_offset_path: Q) -> error::Result<()>
where
    P: std::convert::AsRef<std::path::Path>,
    Q: std::convert::AsRef<std::path::Path>,
{
    let fasta = std::fs::File::open(fasta_path)
        .map(|f| Box::new(f) as Box<dyn std::io::Read>)
        .map(niffler::get_reader)?
        .map(|o| std::io::BufReader::new(o.0))?;

    let output = std::fs::File::create(ref_offset_path).map(std::io::BufWriter::new)?;

    fasta_reader2ref_writer(fasta, output)
}

fn fasta_reader2ref_writer(
    fasta: impl std::io::BufRead,
    mut output: impl std::io::Write,
) -> error::Result<()> {
    let mut reader = fasta.byte_lines();
    let mut ref_name: Option<Vec<u8>> = None;
    let mut ref_len = 0;
    let mut current_ref_len = 0;
    while let Some(Ok(line)) = reader.next() {
        if line.starts_with(b">") {
            if let Some(name) = ref_name {
                output.write_all(&name)?;
                output.write_all(b",")?;
                output.write_all(&ref_len.to_string().into_bytes())?;
                output.write_all(b"\n")?;

                ref_len += current_ref_len;
                current_ref_len = 0;
            }

            ref_name = line.fields().next().map(|l| l[1..].to_vec());
        } else {
            current_ref_len += line.len()
        }
    }

    if let Some(name) = ref_name {
        output.write_all(&name)?;
        output.write_all(b",")?;
        output.write_all(&ref_len.to_string().into_bytes())?;
        output.write_all(b"\n")?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
    use super::*;

    #[test]
    fn fasta2reference_offset() -> error::Result<()> {
        let input = b">random_seq0
CCACAATGTTCCCTCCACACCCAACTCACCAGCACGGAGCATCCCAAGTC
CCACAATGTTCCCTCCACACCCAACTCACCAGCACGGAGCATCCCAAGTC
>random_seq1
GACCGGTTCCTCATACAAGAACGTAAAAAGACGGTAGGGAGGGGACAAGT
>random_seq2
TTTTTGAAAGATATTCCGGTCGTCAGCAGATCCGATCTCCCTGCGACTGA
>random_seq3
TCTAAAACTGTCTTCGGTAGACTCCTACCTGCCTAGTGAAGCTGTCTAGC
>random_seq4
ATACAAAGCTAATGATGAGCGTGACTAAGGACGCGGCTCTTAAGCGTATA
";
        let mut output = Vec::new();

        fasta_reader2ref_writer(&input[..], &mut output)?;

        let truth = b"random_seq0,0
random_seq1,100
random_seq2,150
random_seq3,200
random_seq4,250
";

        assert_eq!(output, truth);

        Ok(())
    }
}
