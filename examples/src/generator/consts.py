"""A module to define const."""

# std import
import enum

# 3rd party import

# project import

NUM_CHR = 5
CHR_BASE_POW = 10  # chromosome length = 2^(CHR_BASE_POW + NUM_CHR - chrom_number)}
CHR_NAME = [f"chr{chrom_number}" for chrom_number in range(1, NUM_CHR + 1)]
CHR2LEN = {
    name: pow(2, CHR_BASE_POW + NUM_CHR - number)
    for (name, number) in zip(CHR_NAME, range(1, NUM_CHR + 1), strict=True)
}
CENTROMERE_RATIO = 0.1
CHR2CENTROMERE_START = {chrom_name: CHR2LEN[chrom_name] // 8 * 5 for chrom_name in CHR2LEN}

DEFAULT_WEIGHT = 10
LOW_WEIGHT = 1

DNA_ALPHABET = ["A", "C", "T", "G"]


class VariantClass(enum.StrEnum):
    """Enumeration of different variant_class ."""

    SNP = "single_nucleotide_polymorphism"
    SINS = "small_insertion"
    SDEL = "small_deletion"
    INS = "insertion"
    DEL = "deletion"
    INV = "inversion"
    DUP = "duplication"
    TRS = "translocation"
    BND = "break_end"


IMPACT = ["HIGH", "MODERATE", "LOW", "MODIFIER"]

IMPACT2EFFECT = {
    "HIGH": {
        "population": [
            "bidirectional_gene_fusion",
            "chromosome",
            "duplication",
            "exon_loss_variant",
            "feature_ablation",
            "frameshift_variant",
            "gene_fusion",
            "gene_fusion",
            "inversion",
            "rare_amino_acid_variant",
            "rearranged_at_DNA_level",
            "splice_acceptor_variant",
            "splice_donor_variant",
            "start_lost",
            "stop_gained",
            "stop_lost",
            "structural_interaction_variant",
        ],
    },
    "MODERATE": {
        "population": [
            "disruptive_inframe_deletion",
            "disruptive_inframe_insertion",
            "inframe_deletion",
            "inframe_insertion",
            "missense_variant",
        ],
    },
    "LOW": {
        "population": [
            "initiator_codon_variant",
            "coding_sequence_variant",
            "splice_region_variant",
            "start_codon_gain_variant",
            "start_retained",
            "stop_retained_variant",
            "synonymous_variant",
        ],
    },
    "MODIFIER": {
        "population": [
            "3_prime_UTR_variant",
            "5_prime_UTR_variant",
            "downstream_gene_variant",
            "exon_variant",
            "duplication",
            "gene_variant",
            "coding_sequence_variant",
            "regulatory_region_variant",
            "transcript_variant",
            "upstream_gene_variant",
        ],
    },
}

GENOTYPES = [
    "Homozygote",
    "Heterozygote",
    "Wild",
]

INHERITANCES = [
    "Denovo",
    "Paternal",
    "Maternal",
    "Biparental",
    "Unknow",
]

PREINDICATION = ["Alport syndrome", "Marfan syndrome"]

HPO_CHOICES = {
    "Alport syndrome": {
        "population": [
            "HP:0000478;HP:0000083;HP:0000407;HP:0000790;HP:0012735",
            "HP:0000822;HP:0012735;HP:0002094;HP:0000093",
        ],
        "weights": [150, 100],
    },
    "Marfan syndrome": {
        "population": [
            "HP:0001166;HP:0100775;HP:0002435",
            "HP:0004942;HP:0000678;HP:0000268",
        ],
        "weights": [130, 130],
    },
}

KARYOTYPIC_SEX = {
    "population": ["XY", "XX"],
    "weights": [305, 205],
}
