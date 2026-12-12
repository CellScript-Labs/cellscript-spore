//! Strict Molecule encoding for the pinned Spore and seal-first Co-Build schemas.
//! Shared by the node runner and the lifecycle comparison.
pub fn word(n: usize) -> Vec<u8> {
    u32::try_from(n).expect("Molecule size").to_le_bytes().to_vec()
}

pub fn table(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut size = 4 * (fields.len() + 1);
    let mut offsets = vec![];
    for field in fields {
        offsets.extend(word(size));
        size += field.len();
    }
    [word(size), offsets, fields.concat()].concat()
}

pub fn bytes(v: &[u8]) -> Vec<u8> {
    [word(v.len()), v.to_vec()].concat()
}

pub fn spore_data(mime: &[u8], content: &[u8]) -> Vec<u8> {
    table(&[bytes(mime), bytes(content), vec![]])
}

pub fn address(script: &[u8]) -> Vec<u8> {
    [word(0), script.to_vec()].concat()
}

pub enum Operation<'a> {
    Mint { to: &'a [u8], digest: &'a [u8] },
    Transfer { from: &'a [u8], to: &'a [u8] },
    Burn { from: &'a [u8] },
}

pub fn action(id: &[u8], operation: Operation<'_>) -> Vec<u8> {
    assert_eq!(id.len(), 32);
    let (kind, data) = match operation {
        Operation::Mint { to, digest } => (0, table(&[id.to_vec(), address(to), digest.to_vec()])),
        Operation::Transfer { from, to } => (1, table(&[id.to_vec(), address(from), address(to)])),
        Operation::Burn { from } => (2, table(&[id.to_vec(), address(from)])),
    };
    [word(kind), data].concat()
}

pub fn envelope(hash: &[u8], body: &[u8]) -> Vec<u8> {
    let item = table(&[vec![0; 32], hash.to_vec(), bytes(body)]);
    let message = table(&[table(&[item])]);
    [word(0xff000001), table(&[bytes(&[]), message])].concat()
}
