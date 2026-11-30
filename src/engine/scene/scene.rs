
use std::cell::RefCell;

use crate::engine::scene::{Node, NodeId, Transform, scene_builder::SceneBuilder};
use indexmap::IndexMap;
use super::component::Component;
#[derive(Debug)]
pub struct Scene {
    pub nodes: IndexMap<NodeId,  RefCell<Node>>,
    pub active_camera: String,
    next_id: NodeId
}

impl Scene {
    pub fn new(active_camera: impl Into<String>) -> SceneBuilder {
        SceneBuilder {
            scene: Self {
                nodes: IndexMap::new(),
                active_camera: active_camera.into(),
                next_id: 0,
            },
        }
    }
    pub fn insert_node(
        &mut self,
        name: impl Into<String>,
        parent: Option<NodeId>,
    ) -> NodeId {
        let id = self.next_id;
        self.next_id += 1;

        let node = Node::new(id, name, parent);
        self.nodes.insert(id, RefCell::new(node));

        if let Some(parent_id) = parent {
            if let Some(parent_node) = self.nodes.get(&parent_id) {
                parent_node.borrow_mut().children.push(id);
            }
        }

        id
    }
    pub fn insert_component(
        &self,
        id: NodeId,
        component: Component,
    ) -> &Self {
        if let Some(node) = self.nodes.get(&id) {
            node.borrow_mut().components.push(component);
        }

        self
    }

    pub fn update_transform(
        &self,
        id: NodeId,
        transform: Transform,
    ) -> &Self {
        if let Some(node) = self.nodes.get(&id) {
            node.borrow_mut().transform = transform;
        }

        self
    }
    pub fn set_active_camera(&mut self, camera: impl Into<String>) {
        self.active_camera = camera.into();
    }
}
//Get Node Impl
#[allow(dead_code)]
impl Scene {
    pub fn get_node(
        &self,
        id: NodeId,
    ) -> Option<std::cell::Ref<'_, Node>> {
        self.nodes.get(&id).map(|node| node.borrow())
    }

    pub fn get_node_mut(
        &self,
        id: NodeId,
    ) -> Option<std::cell::RefMut<'_, Node>> {
        self.nodes.get(&id).map(|node| node.borrow_mut())
    }
}
//Find Node Impl
#[allow(dead_code)]
impl Scene {
    pub fn find_node(
        &self,
        name: &str,
    ) -> Option<std::cell::Ref<'_, Node>> {
        self.nodes
            .values()
            .find(|node| node.borrow().name == name)
            .map(|node| node.borrow())
    }

    pub fn find_node_mut(
        &self,
        name: &str,
    ) -> Option<std::cell::RefMut<'_, Node>> {
        self.nodes
            .values()
            .find(|node| node.borrow().name == name)
            .map(|node| node.borrow_mut())
    }
}
//Get Children
#[allow(dead_code)]
impl Scene {
    pub fn get_children(
        &self,
        parent_id: NodeId,
    ) -> Vec<std::cell::Ref<'_, Node>> {
        self.nodes
            .get(&parent_id)
            .map(|parent| {
                let parent = parent.borrow();

                parent.children
                    .iter()
                    .filter_map(|child_id| self.nodes.get(child_id))
                    .map(|node| node.borrow())
                    .collect()
            })
            .unwrap_or_default()
    }
}