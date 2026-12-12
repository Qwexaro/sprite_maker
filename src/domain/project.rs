use image::{DynamicImage, GenericImageView, GrayImage};
use std::{path::PathBuf, sync::Arc};

pub struct Project {
    pub source_path: Option<PathBuf>,
    pub original: Arc<DynamicImage>,
    pub mask: Arc<GrayImage>,
    undo_stack: Vec<Arc<GrayImage>>,
    redo_stack: Vec<Arc<GrayImage>>,
}

impl Project {
    pub fn new(source_path: Option<PathBuf>, original: DynamicImage) -> Self {
        let (w, h) = original.dimensions();
        let empty_mask = GrayImage::from_pixel(w, h, image::Luma([255]));
        Self {
            source_path,
            original: Arc::new(original),
            mask: Arc::new(empty_mask),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn set_initial_mask(&mut self, new_mask: GrayImage) {
        self.mask = Arc::new(new_mask);
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(Arc::clone(&self.mask));
            self.mask = prev;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(Arc::clone(&self.mask));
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
