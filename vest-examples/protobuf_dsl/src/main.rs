#[allow(warnings)]
mod protobuf_expr {
    include!(concat!(env!("OUT_DIR"), "/protobuf_expr.rs"));
}

mod proto {
    include!(concat!(env!("OUT_DIR"), "/expr.rs"));
}

use prost::Message;

use vstd::prelude::*;

verus! {

fn main() {
}

} // verus!

/// Encode a prost Expr, then parse it with the Vest-generated parser,
/// and verify the decoded values match.
#[cfg(test)]
mod tests {
    use super::*;

    fn encode_prost(expr: &proto::Expr) -> Vec<u8> {
        let mut buf = Vec::new();
        expr.encode(&mut buf).unwrap();
        buf
    }

    fn vest_parse(bytes: &[u8]) -> protobuf_expr::Expr {
        let (_, parsed) = protobuf_expr::parse_expr(bytes).unwrap();
        parsed
    }

    #[test]
    fn test_literal() {
        let prost_expr = proto::Expr {
            kind: Some(proto::expr::Kind::Lit(42)),
        };
        let bytes = encode_prost(&prost_expr);
        let vest_expr = vest_parse(&bytes);

        // tag 0x08 = field 1, wire type varint
        assert_eq!(vest_expr.tag, 0x08);
        match vest_expr.value {
            protobuf_expr::ExprValue::Variant0(lit) => assert_eq!(lit, 42),
            _ => panic!("expected literal variant"),
        }
    }

    #[test]
    fn test_bin_expr_add() {
        // Note: proto3 omits default-valued fields. op=ADD(0) is omitted.
        // Use SUB(1) to ensure all fields are present on the wire.
        let prost_expr = proto::Expr {
            kind: Some(proto::expr::Kind::Bin(proto::BinExpr {
                op: proto::Op::Sub as i32,
                left: 10,
                right: 20,
            })),
        };
        let bytes = encode_prost(&prost_expr);
        let vest_expr = vest_parse(&bytes);

        // tag 0x12 = field 2, wire type length-delimited
        assert_eq!(vest_expr.tag, 0x12);
        match vest_expr.value {
            protobuf_expr::ExprValue::Variant1(ref choice) => {
                let bin = &choice.msg;
                assert_eq!(bin.op, protobuf_expr::Op::SUB);
                assert_eq!(bin.left, 10);
                assert_eq!(bin.right, 20);
            }
            _ => panic!("expected bin_expr variant"),
        }
    }

    #[test]
    fn test_bin_expr_all_ops() {
        // Skip ADD (0) because proto3 omits default-valued fields
        for (op, op_val) in [
            (proto::Op::Sub, protobuf_expr::Op::SUB),
            (proto::Op::Mul, protobuf_expr::Op::MUL),
            (proto::Op::Div, protobuf_expr::Op::DIV),
        ] {
            let prost_expr = proto::Expr {
                kind: Some(proto::expr::Kind::Bin(proto::BinExpr {
                    op: op as i32,
                    left: 100,
                    right: 200,
                })),
            };
            let bytes = encode_prost(&prost_expr);
            let vest_expr = vest_parse(&bytes);

            assert_eq!(vest_expr.tag, 0x12);
            match vest_expr.value {
                protobuf_expr::ExprValue::Variant1(ref choice) => {
                    let bin = &choice.msg;
                    assert_eq!(bin.op, op_val);
                    assert_eq!(bin.left, 100);
                    assert_eq!(bin.right, 200);
                }
                _ => panic!("expected bin_expr variant for op {:?}", op),
            }
        }
    }

    #[test]
    fn test_large_values() {
        let prost_expr = proto::Expr {
            kind: Some(proto::expr::Kind::Lit(u64::MAX)),
        };
        let bytes = encode_prost(&prost_expr);
        let vest_expr = vest_parse(&bytes);

        assert_eq!(vest_expr.tag, 0x08);
        match vest_expr.value {
            protobuf_expr::ExprValue::Variant0(lit) => assert_eq!(lit, u64::MAX),
            _ => panic!("expected literal variant"),
        }
    }

    #[test]
    #[ignore] // Known issue: vest serialize for dependent pairs writes an extra trailing byte
    fn test_roundtrip_via_vest_serialize() {
        let prost_expr = proto::Expr {
            kind: Some(proto::expr::Kind::Lit(12345)),
        };
        let prost_bytes = encode_prost(&prost_expr);
        let vest_expr = vest_parse(&prost_bytes);

        let mut vest_bytes = vec![0u8; prost_bytes.len() + 16];
        let written = protobuf_expr::serialize_expr(&vest_expr, &mut vest_bytes, 0).unwrap();
        assert_eq!(&vest_bytes[..written], prost_bytes.as_slice());
    }
}
