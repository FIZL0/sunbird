//! `ui.mount` in the `status-bar` slot: a plugin's row of text drawn along the
//! window's bottom, redrawn whenever a node in it changes.

use std::{
   collections::BTreeMap,
   sync::{
      Arc,
      Mutex,
      Weak,
   },
};

use crate::{
   StatusBarSpec,
   StatusSegment,
   wasm::{
      bindings::sunbird::plugin::ui,
      imports::{
         next_id,
         refusal,
      },
      lock,
      pages::NodeData,
   },
};

/// A shown bar's plugin and root node.
type Shown = (String, Weak<Mutex<NodeData>>);

/// Each shown bar by platform id.
static BARS: Mutex<BTreeMap<u64, Shown>> = Mutex::new(BTreeMap::new());

/// The segments a status bar row's children make: each text is one, left to
/// right, and a divider sends the texts after it to the right end. A `label`
/// text is drawn as a block filled with its color. Other kinds are left out.
pub(crate) fn segments<'a>(children: impl IntoIterator<Item = &'a ui::Component>) -> StatusBarSpec {
   let mut bar = StatusBarSpec::default();
   let mut right = false;
   for child in children {
      match child {
         ui::Component::Text(text) => {
            let side = if right { &mut bar.right } else { &mut bar.left };
            side.push(StatusSegment {
               text:  text.value.clone(),
               color: text.color,
               block: text.style == ui::TextStyle::Label,
            });
         },
         ui::Component::Divider => right = true,
         _ => {},
      }
   }
   bar
}

/// The bar `root` draws, or `None` when it is not a row.
fn spec(root: &Arc<Mutex<NodeData>>) -> Option<StatusBarSpec> {
   let data = lock(root);
   if !matches!(data.component(), Some(ui::Component::Row(_))) {
      return None;
   }
   let children = data.children.clone();
   drop(data);
   let components = children
      .iter()
      .filter_map(|child| lock(child).component().cloned())
      .collect::<Vec<_>>();
   Some(segments(&components))
}

/// Shows `root`'s row on the status bar and returns its platform id.
pub(crate) fn mount(plugin: &str, root: &Arc<Mutex<NodeData>>) -> Result<u64, ui::UiError> {
   let platform = crate::platform().ok_or(ui::UiError::NotOnThisPlatform)?;
   let bar = spec(root).ok_or(ui::UiError::WrongKind)?;
   let id = next_id();
   platform.show_status_bar(plugin, id, &bar).map_err(refusal)?;
   lock(&BARS).insert(id, (plugin.to_owned(), Arc::downgrade(root)));
   Ok(id)
}

/// Redraws the status bar `node` is on, if it is on one.
pub(crate) fn redraw(node: &Arc<Mutex<NodeData>>) {
   let mut root = Arc::clone(node);
   loop {
      let parent = lock(&root).parent.upgrade();
      match parent {
         Some(parent) => root = parent,
         None => break,
      }
   }
   let shown = lock(&BARS)
      .iter()
      .filter(|(_, (_, shown))| shown.upgrade().is_some_and(|shown| Arc::ptr_eq(&shown, &root)))
      .map(|(id, (plugin, _))| (*id, plugin.clone()))
      .collect::<Vec<_>>();
   if shown.is_empty() {
      return;
   }
   let (Some(bar), Some(platform)) = (spec(&root), crate::platform()) else {
      return;
   };
   for (id, plugin) in shown {
      let _ = platform.show_status_bar(&plugin, id, &bar);
   }
}

pub(crate) fn unmount(id: u64) {
   lock(&BARS).remove(&id);
   if let Some(platform) = crate::platform() {
      platform.unmount_status_bar(id);
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn text(value: &str, style: ui::TextStyle, color: Option<u32>) -> ui::Component {
      ui::Component::Text(ui::Text {
         value: value.to_owned(),
         style,
         color,
      })
   }

   #[test]
   fn divider_splits_left_from_right() {
      let bar = segments(&[
         text("NORMAL", ui::TextStyle::Label, Some(0x98_C3_79)),
         text("g", ui::TextStyle::Body, None),
         ui::Component::Divider,
         text("general", ui::TextStyle::Muted, None),
      ]);
      assert_eq!(bar.left, vec![
         StatusSegment {
            text:  "NORMAL".to_owned(),
            color: Some(0x98_C3_79),
            block: true,
         },
         StatusSegment {
            text:  "g".to_owned(),
            color: None,
            block: false,
         },
      ]);
      assert_eq!(bar.right, vec![StatusSegment {
         text:  "general".to_owned(),
         color: None,
         block: false,
      }]);
   }

   #[test]
   fn other_kinds_are_left_out() {
      let bar = segments(&[
         ui::Component::Toggle(ui::Toggle {
            label: "x".to_owned(),
            on:    true,
         }),
         text("a", ui::TextStyle::Body, None),
      ]);
      assert_eq!(bar.left.len(), 1);
      assert_eq!(bar.right, Vec::new());
   }
}
