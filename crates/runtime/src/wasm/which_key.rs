//! `ui.mount` in the `which-key` slot: a plugin's box of next keys above the
//! status bar, redrawn whenever a node in it changes.

use std::{
   collections::BTreeMap,
   sync::{
      Arc,
      Mutex,
      Weak,
   },
};

use crate::{
   StatusSegment,
   WhichKeySpec,
   wasm::{
      bindings::sunbird::plugin::ui,
      imports::{
         next_id,
         refusal,
      },
      lock,
      pages::NodeData,
      status_bar,
   },
};

/// A shown box's plugin and root node.
type Shown = (String, Weak<Mutex<NodeData>>);

/// Each shown box by platform id.
static BOXES: Mutex<BTreeMap<u64, Shown>> = Mutex::new(BTreeMap::new());

/// One child of the box's column, with a row's own children.
pub(crate) enum Line {
   Row(Vec<ui::Component>),
   Other(ui::Component),
}

/// The box a column's children make: a row is a line of its texts, left to
/// right (a `label` text marks a key), a text is a line of its own, and a
/// divider starts the next group of lines. A `heading` text is the box's
/// title and a `muted` text a hint in its footer instead. Other kinds are
/// left out. The desktop draws the groups one under another, in one narrow
/// column.
pub(crate) fn columns(lines: &[Line]) -> WhichKeySpec {
   let mut keys = WhichKeySpec {
      columns: vec![Vec::new()],
      ..WhichKeySpec::default()
   };
   for line in lines {
      if let Line::Other(ui::Component::Text(text)) = line {
         match text.style {
            ui::TextStyle::Heading => {
               keys.title.get_or_insert_with(|| text.value.clone());
               continue;
            },
            ui::TextStyle::Muted => {
               keys.footer.push(StatusSegment {
                  text:  text.value.clone(),
                  color: text.color,
                  block: false,
               });
               continue;
            },
            _ => {},
         }
      }
      let texts: Vec<StatusSegment> = match line {
         Line::Row(children) => {
            let bar = status_bar::segments(children);
            bar.left.into_iter().chain(bar.right).collect()
         },
         Line::Other(ui::Component::Divider) => {
            if keys.columns.last().is_some_and(|column| !column.is_empty()) {
               keys.columns.push(Vec::new());
            }
            continue;
         },
         Line::Other(text @ ui::Component::Text(_)) => status_bar::segments([text]).left,
         Line::Other(_) => continue,
      };
      if let (false, Some(column)) = (texts.is_empty(), keys.columns.last_mut()) {
         column.push(texts);
      }
   }
   keys.columns.retain(|column| !column.is_empty());
   keys
}

/// The box `root` draws, or `None` when it is not a column.
fn spec(root: &Arc<Mutex<NodeData>>) -> Option<WhichKeySpec> {
   let data = lock(root);
   if !matches!(data.component(), Some(ui::Component::Column(_))) {
      return None;
   }
   let children = data.children.clone();
   drop(data);
   let lines = children
      .iter()
      .filter_map(|child| {
         let data = lock(child);
         if matches!(data.component(), Some(ui::Component::Row(_))) {
            let kids = data.children.clone();
            drop(data);
            let kids = kids.iter().filter_map(|kid| lock(kid).component().cloned());
            Some(Line::Row(kids.collect()))
         } else {
            data.component().cloned().map(Line::Other)
         }
      })
      .collect::<Vec<_>>();
   Some(columns(&lines))
}

/// Shows `root`'s column in the which-key box and returns its platform id.
pub(crate) fn mount(plugin: &str, root: &Arc<Mutex<NodeData>>) -> Result<u64, ui::UiError> {
   let platform = crate::platform().ok_or(ui::UiError::NotOnThisPlatform)?;
   let keys = spec(root).ok_or(ui::UiError::WrongKind)?;
   let id = next_id();
   platform.show_which_key(plugin, id, &keys).map_err(refusal)?;
   lock(&BOXES).insert(id, (plugin.to_owned(), Arc::downgrade(root)));
   Ok(id)
}

/// Redraws the which-key box `node` is in, if it is in one.
pub(crate) fn redraw(node: &Arc<Mutex<NodeData>>) {
   let mut root = Arc::clone(node);
   loop {
      let parent = lock(&root).parent.upgrade();
      match parent {
         Some(parent) => root = parent,
         None => break,
      }
   }
   let shown = lock(&BOXES)
      .iter()
      .filter(|(_, (_, shown))| shown.upgrade().is_some_and(|shown| Arc::ptr_eq(&shown, &root)))
      .map(|(id, (plugin, _))| (*id, plugin.clone()))
      .collect::<Vec<_>>();
   if shown.is_empty() {
      return;
   }
   let (Some(keys), Some(platform)) = (spec(&root), crate::platform()) else {
      return;
   };
   for (id, plugin) in shown {
      let _ = platform.show_which_key(&plugin, id, &keys);
   }
}

pub(crate) fn unmount(id: u64) {
   lock(&BOXES).remove(&id);
   if let Some(platform) = crate::platform() {
      platform.unmount_which_key(id);
   }
}

#[cfg(test)]
mod tests {
   use super::*;
   use crate::wasm::pages::Made;

   fn text(value: &str, style: ui::TextStyle) -> ui::Component {
      ui::Component::Text(ui::Text {
         value: value.to_owned(),
         style,
         color: None,
      })
   }

   fn segment(text: &str, block: bool) -> StatusSegment {
      StatusSegment {
         text:  text.to_owned(),
         color: None,
         block,
      }
   }

   #[test]
   fn rows_are_lines_and_dividers_start_columns() {
      let keys = columns(&[
         Line::Other(text("g  +go", ui::TextStyle::Body)),
         Line::Row(vec![
            text("f", ui::TextStyle::Label),
            text("find", ui::TextStyle::Body),
         ]),
         Line::Other(ui::Component::Divider),
         Line::Row(vec![
            text("v", ui::TextStyle::Label),
            ui::Component::Divider,
            text("+voice", ui::TextStyle::Muted),
         ]),
      ]);
      assert_eq!(keys.columns, vec![
         vec![vec![segment("g  +go", false)], vec![
            segment("f", true),
            segment("find", false)
         ],],
         vec![vec![segment("v", true), segment("+voice", false)]],
      ]);
      assert_eq!(keys.title, None);
      assert_eq!(keys.footer, []);
   }

   #[test]
   fn a_heading_is_the_title_and_muted_texts_the_footer() {
      let keys = columns(&[
         Line::Other(text("Space", ui::TextStyle::Heading)),
         Line::Other(text("later", ui::TextStyle::Heading)),
         Line::Row(vec![
            text("f", ui::TextStyle::Label),
            text("find", ui::TextStyle::Body),
         ]),
         Line::Other(text("<esc>", ui::TextStyle::Muted)),
         Line::Other(text("close", ui::TextStyle::Muted)),
      ]);
      assert_eq!(keys.title.as_deref(), Some("Space"));
      assert_eq!(keys.columns, vec![vec![vec![segment("f", true), segment("find", false)]]]);
      assert_eq!(keys.footer, vec![segment("<esc>", false), segment("close", false)]);
   }

   fn stack() -> ui::Stack {
      ui::Stack {
         gap:   ui::Space::None,
         align: ui::Align::Start,
         wrap:  false,
      }
   }

   fn node(tag: u32, component: ui::Component) -> Arc<Mutex<NodeData>> {
      NodeData::new(tag, Made::Component(component))
   }

   fn adopt(parent: &Arc<Mutex<NodeData>>, child: Arc<Mutex<NodeData>>) {
      lock(&child).parent = Arc::downgrade(parent);
      lock(parent).children.push(child);
   }

   #[test]
   fn a_sample_root_makes_its_box() {
      let root = node(1, ui::Component::Column(stack()));
      adopt(&root, node(2, text("Space", ui::TextStyle::Heading)));
      let row = node(3, ui::Component::Row(stack()));
      adopt(&row, node(4, text("f", ui::TextStyle::Label)));
      adopt(&row, node(5, text("find", ui::TextStyle::Body)));
      adopt(&root, row);
      adopt(&root, node(6, ui::Component::Divider));
      let row = node(7, ui::Component::Row(stack()));
      adopt(&row, node(8, text("v", ui::TextStyle::Label)));
      adopt(&root, row);
      let keys = spec(&root).expect("a column makes a box");
      assert_eq!(keys.title.as_deref(), Some("Space"));
      assert_eq!(keys.columns, vec![
         vec![vec![segment("f", true), segment("find", false)]],
         vec![vec![segment("v", true)]],
      ]);
      // Only a column is a box's root.
      assert_eq!(spec(&node(9, ui::Component::Row(stack()))), None);
   }

   #[test]
   fn no_texts_is_empty() {
      let keys = columns(&[
         Line::Other(ui::Component::Divider),
         Line::Row(vec![ui::Component::Divider]),
         Line::Other(ui::Component::Toggle(ui::Toggle {
            label: "x".to_owned(),
            on:    true,
         })),
      ]);
      assert!(keys.is_empty());
      assert_eq!(keys.columns, Vec::<Vec<Vec<StatusSegment>>>::new());
   }
}
