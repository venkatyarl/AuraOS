extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

pub struct PeopleSourceMeetingTranscript {
    transcript: Vec<String>,
}

impl PeopleSourceMeetingTranscript {
    pub fn new() -> Self {
        PeopleSourceMeetingTranscript { transcript: Vec::new() }
    }

    pub fn add_transcript(&mut self, text: String) {
        self.transcript.push(text);
    }

    pub fn get_transcript(&self) -> &Vec<String> {
        &self.transcript
    }

    pub fn remove_last_transcript(&mut self) {
        if let Some(_) = self.transcript.pop() {
            // do nothing, just removed the last element
        }
    }

    pub fn count_transcripts(&self) -> usize {
        self.transcript.len()
    }

    pub fn get_nth_transcript(&self, n: usize) -> Option<&String> {
        if n < self.transcript.len() {
            Some(&self.transcript[n])
        } else {
            None
        }
    }
}