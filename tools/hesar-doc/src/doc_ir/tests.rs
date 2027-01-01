#[cfg(test)]
mod tests {
    use crate::doc_ir::DocIr;

    #[test]
    fn sample_fixture_deserializes_and_slices_match() {
        let raw = include_str!("../../fixtures/sample-doc-ir.json");
        let ir: DocIr = serde_json::from_str(raw).expect("valid sample-doc-ir.json");
        assert_eq!(ir.schema_version, "1.2");
        assert_eq!(ir.items.len(), 3);

        for item in &ir.items {
            for t in &item.types_referenced {
                assert_eq!(&item.signature[t.byte_start..t.byte_end], t.name);
            }
            for c in &item.calls {
                assert!(c.byte_end <= item.source.body.len());
            }
        }
    }
}
