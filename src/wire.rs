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

#[derive(Clone, Copy)]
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

// The two codecs share business inputs. Hash the full serialized Lock Script.
pub fn native(target: &[u8], id: &[u8], operation: Operation<'_>, hash: impl Fn(&[u8]) -> [u8; 32]) -> Vec<u8> {
    assert_eq!((target.len(), id.len()), (32, 32));
    let zero = [0u8; 32];
    let (kind, sender, recipient, digest): (usize, _, _, &[u8]) = match operation {
        Operation::Mint { to, digest } => (0, zero, hash(to), digest),
        Operation::Transfer { from, to } => (1, hash(from), hash(to), &zero),
        Operation::Burn { from } => (2, hash(from), zero, &zero),
    };
    assert_eq!(digest.len(), 32);
    [b"CSARGv1\0".as_slice(), target, &word(kind), id, &sender, &recipient, digest].concat()
}

pub fn input_type(payload: &[u8]) -> Vec<u8> {
    table(&[vec![], bytes(payload), vec![]])
}
