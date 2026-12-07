//! `ui.mount` in the `which-key` slot: a plugin's box of next keys near the
//! window's bottom right, redrawn whenever a node in it changes.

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
/// right (a `label` text a block filled with its color), a text is a line of
/// its own, and a divider starts the next column. Other kinds are left out.
pub(crate) fn columns(lines: &[Line]) -> WhichKeySpec {
   let mut keys = WhichKeySpec { columns: vec![Vec::new()] };
   for line in lines {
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
   if !matches!(data.component, ui::Component::Column(_)) {
      return None;
   }
   let children = data.children.clone();
   drop(data);
   let lines = children
      .iter()
      .map(|child| {
         let data = lock(child);
         if matches!(data.component, ui::Component::Row(_)) {
            let kids = data.children.clone();
            drop(data);
            Line::Row(kids.iter().map(|kid| lock(kid).component.clone()).collect())
         } else {
            Line::Other(data.component.clone())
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
         Line::Other(text("Space", ui::TextStyle::Heading)),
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
         vec![vec![segment("Space", false)], vec![
            segment("f", true),
            segment("find", false)
         ],],
         vec![vec![segment("v", true), segment("+voice", false)]],
      ]);
   }

   fn stack() -> ui::Stack {
      ui::Stack {
         gap:   ui::Space::None,
         align: ui::Align::Start,
         wrap:  false,
      }
   }

   fn adopt(parent: &Arc<Mutex<NodeData>>, child: Arc<Mutex<NodeData>>) {
      lock(&child).parent = Arc::downgrade(parent);
      lock(parent).children.push(child);
   }

   #[test]
   fn a_sample_root_makes_its_box() {
      let root = NodeData::new(1, ui::Component::Column(stack()));
      adopt(&root, NodeData::new(2, text("Space", ui::TextStyle::Heading)));
      let row = NodeData::new(3, ui::Component::Row(stack()));
      adopt(&row, NodeData::new(4, text("f", ui::TextStyle::Label)));
      adopt(&row, NodeData::new(5, text("find", ui::TextStyle::Body)));
      adopt(&root, row);
      adopt(&root, NodeData::new(6, ui::Component::Divider));
      let row = NodeData::new(7, ui::Component::Row(stack()));
      adopt(&row, NodeData::new(8, text("v", ui::TextStyle::Label)));
      adopt(&root, row);
      assert_eq!(spec(&root).map(|keys| keys.columns), Some(vec![
         vec![vec![segment("Space", false)], vec![
            segment("f", true),
            segment("find", false)
         ]],
         vec![vec![segment("v", true)]],
      ]));
      // Only a column is a box's root.
      assert_eq!(spec(&NodeData::new(9, ui::Component::Row(stack()))), None);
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
