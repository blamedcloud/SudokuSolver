use std::collections::BTreeSet;
use crate::variant_rules::arrow_rule::ArrowRule;

pub struct VariantBuilder {
    pub arrows: BTreeSet<ArrowRule>,
}

impl VariantBuilder {
    pub fn new() -> VariantBuilder {
        Self {
            arrows: BTreeSet::new(),
        }
    }

    pub fn add_arrow_rule(&mut self, arrow_rule: ArrowRule) {
        self.arrows.insert(arrow_rule);
    }
}
