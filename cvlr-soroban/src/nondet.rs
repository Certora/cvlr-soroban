use cvlr_nondet::{cvlr_nondet_i32, cvlr_nondet_u32, cvlr_nondet_u64, nondet, Nondet};
use soroban_sdk::{
    auth::Context, crypto::Hash, Address, Bytes, Duration, Env, IntoVal, Map, String, Symbol,
    Timepoint, TryFromVal, Val, Vec, I256, U256,
};

#[cfg(feature = "muxedaddress")]
use soroban_sdk::MuxedAddress;

use seq_macro::seq;

pub fn nondet_val() -> Val {
    let v: u64 = nondet();
    Val::from_payload(v)
}

pub fn nondet_hash() -> Hash<32> {
    let env: Env = Env::default();
    let bytes: Bytes = nondet_val().into_val(&env);
    env.crypto().sha256(&bytes)
}

pub fn nondet_context() -> Context {
    let env: Env = Env::default();
    let val = nondet_val();
    Context::try_from_val(&env, &val).expect("nondet context")
}

pub fn nondet_address() -> Address {
    let v: u64 = nondet();
    let val = Val::from_payload((v << 8) | 77);
    Address::try_from_val(&Env::default(), &val).unwrap()
}

#[cfg(feature = "muxedaddress")]
pub fn nondet_muxedaddress() -> MuxedAddress {
    MuxedAddress::from(nondet_address())
}

pub fn nondet_map_internal<K, V>(newk: fn() -> K, newv: fn() -> V) -> Map<K, V>
where
    K: IntoVal<Env, Val> + TryFromVal<Env, Val>,
    V: IntoVal<Env, Val> + TryFromVal<Env, Val>,
{
    let env = Env::default();
    let mut out: Map<K, V> = Map::new(&env);

    let l: u32 = nondet();
    seq!(i in 0..5 {
      if i < l {
        out.set(newk(), newv());
      }
    });

    out
}

pub fn nondet_map<K, V>() -> Map<K, V>
where
    K: Nondet + IntoVal<Env, Val> + TryFromVal<Env, Val>,
    V: Nondet + IntoVal<Env, Val> + TryFromVal<Env, Val>,
{
    nondet_map_internal(Nondet::nondet, Nondet::nondet)
}

pub fn nondet_map_address<V>() -> Map<Address, V>
where
    V: Nondet + IntoVal<Env, Val> + TryFromVal<Env, Val>,
{
    nondet_map_internal(nondet_address, Nondet::nondet)
}

pub fn nondet_vec_internal<V>(newv: fn() -> V) -> Vec<V>
where
    V: IntoVal<Env, Val> + TryFromVal<Env, Val>,
{
    let env = Env::default();
    let mut out: Vec<V> = Vec::new(&env);

    let l = nondet();
    seq!(i in 0..5 {
      if i < l {
        out.push_back(newv());
      }
    });

    out
}

pub fn nondet_vec<V>() -> Vec<V>
where
    V: Nondet + IntoVal<Env, Val> + TryFromVal<Env, Val>,
{
    nondet_vec_internal(Nondet::nondet)
}

pub fn nondet_vec_address() -> Vec<Address> {
    nondet_vec_internal(nondet_address)
}

pub fn nondet_vec_symbol() -> Vec<Symbol> {
    nondet_vec_internal(nondet_symbol)
}

pub fn nondet_symbol() -> Symbol {
    let v: u64 = nondet();
    let val = Val::from_payload((v << 8) | 74);
    Symbol::try_from_val(&Env::default(), &val).unwrap()
}

#[macro_export]
macro_rules! nondet_bytes_fn {
    ($name:ident, $n:literal) => {
        pub fn $name() -> ::soroban_sdk::Bytes {
            let env = ::soroban_sdk::Env::default();
            let arr: [u8; $n] = ::seq_macro::seq!(I in 0..$n {
                [ #( { let _ = I; ::cvlr::nondet::nondet::<u8>() }, )* ]
            });
            ::soroban_sdk::Bytes::from_array(&env, &arr)
        }
    };
}

#[macro_export]
macro_rules! nondet_bytesn_fn {
    ($name:ident, $n:literal) => {
        pub fn $name() -> ::soroban_sdk::BytesN<$n> {
            let env = ::soroban_sdk::Env::default();
            let arr: [u8; $n] = ::seq_macro::seq!(I in 0..$n {
                [ #( { let _ = I; ::cvlr::nondet::nondet::<u8>() }, )* ]
            });
            ::soroban_sdk::BytesN::<$n>::from_array(&env, &arr)
        }
    };
}

pub fn nondet_bytes_internal(sz: u32) -> Bytes {
    let mut out: Bytes = Bytes::new(&Env::default());
    seq!(i in 0..10 {
      if i < sz/32 {
        out.append(&nondet_u256().to_be_bytes());
      }
    });
    out
}

pub fn nondet_bytes() -> Bytes {
    let sz: u8 = nondet();
    nondet_bytes_internal(sz.into())
}

pub fn nondet_bytes1() -> Bytes {
    nondet_bytes_internal(1)
}

pub fn nondet_duration() -> Duration {
    Duration::from_seconds(&Env::default(), nondet())
}

pub fn nondet_timepoint() -> Timepoint {
    Timepoint::from_unix(&Env::default(), nondet())
}

pub fn nondet_string() -> String {
    String::from(nondet_bytes())
}

pub fn nondet_u256() -> U256 {
    U256::from_parts(&Env::default(), nondet(), nondet(), nondet(), nondet())
}

pub fn nondet_i32() -> i32 {
    cvlr_nondet_i32()
}

pub fn nondet_u32() -> u32 {
    cvlr_nondet_u32()
}

pub fn nondet_u64() -> u64 {
    cvlr_nondet_u64()
}

pub fn nondet_i256() -> I256 {
    I256::from_parts(&Env::default(), nondet(), nondet(), nondet(), nondet())
}

pub fn nondet_i128() -> i128 {
    ((nondet_u64() as i128) << 64) | (nondet_u64() as i128)
}

pub fn nondet_u128() -> u128 {
    ((nondet_u64() as u128) << 64) | (nondet_u64() as u128)
}

pub fn nondet_bool() -> bool {
    cvlr_nondet_u64() > 0
}

pub fn nondet_option<T>(o: T) -> Option<T> {
    if nondet_bool() {
        Some(o)
    } else {
        None
    }
}
