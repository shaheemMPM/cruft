use std::collections::BTreeMap;

/// A simple tree (sorted) for pretty printing
#[derive(Default)]
pub struct Branch {
    pub children: BTreeMap<String, Branch>,
}

impl Branch {
    pub fn insert<I: Iterator<Item = String>>(&mut self, mut comps: I) {
        if let Some(part) = comps.next() {
            self.children.entry(part).or_default().insert(comps);
        }
    }
}

pub fn print_with_root(tree: &Branch, root_label: &str) {
    println!("{}", root_label);
    let total = tree.children.len();
    for (idx, (name, child)) in tree.children.iter().enumerate() {
        let last = idx + 1 == total;
        print_branch(child, name, String::new(), last);
    }
}

fn print_branch(branch: &Branch, name: &str, prefix: String, is_last: bool) {
    println!("{}{} {}", prefix, if is_last { "└─" } else { "├─" }, name);

    let new_prefix = format!("{}{}", prefix, if is_last { "   " } else { "│  " });
    let total = branch.children.len();
    for (idx, (child_name, child)) in branch.children.iter().enumerate() {
        let last = idx + 1 == total;
        print_branch(child, child_name, new_prefix.clone(), last);
    }
}
