extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

pub struct AuraScreenshotMgr {
    screenshots: Vec<String>,
}

impl AuraScreenshotMgr {
    pub fn new() -> Self {
        AuraScreenshotMgr {
            screenshots: Vec::new(),
        }
    }

    pub fn add_screenshot(&mut self, screenshot: String) {
        self.screenshots.push(screenshot);
    }

    pub fn get_screenshot_count(&self) -> usize {
        self.screenshots.len()
    }

    pub fn get_screenshot(&self, index: usize) -> Option<&String> {
        self.screenshots.get(index)
    }

    pub fn remove_screenshot(&mut self, index: usize) -> Option<String> {
        if index < self.screenshots.len() {
            Some(self.screenshots.remove(index))
        } else {
            None
        }
    }

    pub fn clear_screenshots(&mut self) {
        self.screenshots.clear();
    }
}