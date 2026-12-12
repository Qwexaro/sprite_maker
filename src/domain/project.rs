use image::{DynamicImage, GenericImageView, GrayImage};
use std::path::PathBuf;

pub struct Project {
    pub source_path: Option<PathBuf>,
    pub original: DynamicImage,
    pub mask: GrayImage,
    undo_stack: Vec<GrayImage>,
    redo_stack: Vec<GrayImage>,
}

impl Project {
    pub fn new(source_path: Option<PathBuf>, original: DynamicImage) -> Self {
        let (w, h) = original.dimensions();
        let empty_mask = GrayImage::from_pixel(w, h, image::Luma([255]));
        Self {
            source_path,
            original,
            mask: empty_mask,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn set_mask(&mut self, new_mask: GrayImage) {
        self.push_undo();
        self.mask = new_mask;
    }

    pub fn push_undo(&mut self) {
        if self.undo_stack.len() >= 20 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.mask.clone());
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.mask.clone());
            self.mask = prev;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.mask.clone());
            self.mask = next;
            true
        } else {
            false
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
