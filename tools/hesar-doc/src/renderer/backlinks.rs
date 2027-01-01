use crate::doc_ir::{DocIr, DocItem};
use crate::renderer::html::{guide_href, item_href};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct Backlink {
    pub label: String,
    pub href_from_item: String,
    pub reason: String,
}

pub struct SiteIndex<'a> {
    pub ir: &'a DocIr,
    pub items_by_id: HashMap<&'a str, &'a DocItem>,
    pub modules: BTreeMap<&'a str, Vec<&'a DocItem>>,
    pub called_by: HashMap<String, Vec<Backlink>>,
}

impl<'a> SiteIndex<'a> {
    pub fn build(ir: &'a DocIr, guides: &[(String, String)]) -> Self {
        let mut items_by_id = HashMap::new();
        let mut modules: BTreeMap<&'a str, Vec<&'a DocItem>> = BTreeMap::new();

        for item in &ir.items {
            items_by_id.insert(item.id.as_str(), item);
            modules.entry(item.module.as_str()).or_default().push(item);
        }
        for list in modules.values_mut() {
            list.sort_by(|a, b| a.id.cmp(&b.id));
        }

        let mut called_by: HashMap<String, Vec<Backlink>> = HashMap::new();
        for item in &ir.items {
            let mut seen_targets = std::collections::HashSet::new();
            for c in &item.calls {
                if seen_targets.insert(c.target_id.as_str()) {
                    called_by.entry(c.target_id.clone()).or_default().push(Backlink {
                        label: item.id.clone(),
                        href_from_item: item_href(&item.id, 1),
                        reason: "calls".to_string(),
                    });
                }
            }
            for t in &item.types_referenced {
                if seen_targets.insert(t.target_id.as_str()) {
                    called_by.entry(t.target_id.clone()).or_default().push(Backlink {
                        label: item.id.clone(),
                        href_from_item: item_href(&item.id, 1),
                        reason: "signature type".to_string(),
                    });
                }
            }
        }

        for (guide_name, raw_md) in guides {
            for target_id in extract_prose_cites(raw_md) {
                called_by.entry(target_id).or_default().push(Backlink {
                    label: format!("Guide: {guide_name}"),
                    href_from_item: guide_href(guide_name, 1),
                    reason: "prose citation".to_string(),
                });
            }
        }

        Self { ir, items_by_id, modules, called_by }
    }
}

pub fn extract_prose_cites(md: &str) -> Vec<String> {
    let mut cites = Vec::new();
    let mut rest = md;
    while let Some(start) = rest.find("[[cite:") {
        let after = &rest[start + 7..];
        if let Some(end) = after.find("]]") {
            let id = after[..end].trim();
            if !id.is_empty() {
                cites.push(id.to_string());
            }
            rest = &after[end + 2..];
        } else {
            break;
        }
    }
    cites
}
