//! User profile storage — JSON-backed, atomic writes
//!
//! UserProfile itself doesn't derive Serialize/Deserialize to keep lib.rs simple.
//! We use a mirror struct (UserProfileJson) for persistence.

use crate::{UserProfile, UserId, UserRole, Avatar, EnrolledBiometrics, UserPreferences, Hand, TextSize, NotificationLevel};
use std::path::{Path, PathBuf};
use std::fs;
use std::io;
use serde::{Serialize, Deserialize};

#[derive(Debug)]
pub enum ProfileError {
    NotFound(UserId),
    Io(io::Error),
    Corrupt(String),
}

impl From<io::Error> for ProfileError {
    fn from(e: io::Error) -> Self { ProfileError::Io(e) }
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProfileError::NotFound(id) => write!(f, "User {} not found", id.0),
            ProfileError::Io(e) => write!(f, "IO error: {}", e),
            ProfileError::Corrupt(s) => write!(f, "Corrupt profile: {}", s),
        }
    }
}

pub struct ProfileStore {
    root: PathBuf,
}

impl ProfileStore {
    pub fn new(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        Ok(Self { root: root.to_path_buf() })
    }

    /// Create store without verifying directory — last-resort fallback.
    pub fn new_unchecked(root: &Path) -> Self {
        Self { root: root.to_path_buf() }
    }

    fn profile_path(&self, id: UserId) -> PathBuf {
        self.root.join(format!("{}.profile.json", id.0))
    }

    pub fn save(&self, profile: &UserProfile) -> Result<(), ProfileError> {
        let mirror = UserProfileJson::from_profile(profile);
        let json = serde_json::to_string_pretty(&mirror)
            .map_err(|e| ProfileError::Corrupt(e.to_string()))?;
        let path = self.profile_path(profile.id);
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, &json)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    pub fn load(&self, id: UserId) -> Result<UserProfile, ProfileError> {
        let path = self.profile_path(id);
        if !path.exists() {
            return Err(ProfileError::NotFound(id));
        }
        let json = fs::read_to_string(&path)?;
        let mirror: UserProfileJson = serde_json::from_str(&json)
            .map_err(|e| ProfileError::Corrupt(e.to_string()))?;
        Ok(mirror.into_profile())
    }

    pub fn list(&self) -> Result<Vec<UserProfile>, ProfileError> {
        let mut profiles = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.ends_with(".profile.json") {
                let json = fs::read_to_string(entry.path())?;
                match serde_json::from_str::<UserProfileJson>(&json) {
                    Ok(m) => profiles.push(m.into_profile()),
                    Err(e) => log::warn!("Skipping corrupt profile {}: {}", name, e),
                }
            }
        }
        profiles.sort_by_key(|p| p.last_active_at);
        profiles.reverse();
        Ok(profiles)
    }

    pub fn delete(&self, id: UserId) -> Result<(), ProfileError> {
        let path = self.profile_path(id);
        if !path.exists() {
            return Err(ProfileError::NotFound(id));
        }
        fs::remove_file(path)?;
        Ok(())
    }

    pub fn next_id(&self) -> Result<UserId, ProfileError> {
        let profiles = self.list()?;
        let max = profiles.iter().map(|p| p.id.0).max().unwrap_or(0);
        Ok(UserId(max + 1))
    }
}

// ── JSON mirror for persistence ───────────────────────────────────────────────

#[derive(Serialize, Deserialize)]
pub struct UserProfileJson {
    pub id: u64,
    pub name: String,
    pub display_name: String,
    pub avatar: AvatarJson,
    pub role: UserRoleJson,
    pub face_enrolled: bool,
    pub face_angles: u8,
    pub voice_enrolled: bool,
    pub voice_phrases: u8,
    pub phone_paired: bool,
    pub phone_name: Option<String>,
    pub typing_pattern: bool,
    pub custom_gesture: bool,
    pub pin_set: bool,
    pub recovery_key: bool,
    pub theme: String,
    pub language: String,
    pub timezone: String,
    pub companion_name: String,
    pub companion_voice: String,
    pub companion_personality: String,
    pub dominant_hand: String,
    pub text_size: String,
    pub reduce_motion: bool,
    pub high_contrast: bool,
    pub notification_level: String,
    pub created_at: u64,
    pub last_active_at: u64,
    pub login_count: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AvatarJson {
    GeneratedFromFace,
    Emoji { emoji: String },
    Initials { text: String, r: u8, g: u8, b: u8 },
}

#[derive(Serialize, Deserialize)]
pub enum UserRoleJson { Owner, Adult, Child, Guest, Managed }

impl UserProfileJson {
    pub fn from_profile(p: &UserProfile) -> Self {
        Self {
            id: p.id.0,
            name: p.name.clone(),
            display_name: p.display_name.clone(),
            avatar: match &p.avatar {
                None => AvatarJson::Initials {
                    text: p.display_name.chars().next().map(|c| c.to_string()).unwrap_or_default(),
                    r: 100, g: 149, b: 237,
                },
                Some(Avatar::GeneratedFromFace) => AvatarJson::GeneratedFromFace,
                Some(Avatar::Emoji(s)) => AvatarJson::Emoji { emoji: s.clone() },
                Some(Avatar::Initials { text, color }) => AvatarJson::Initials {
                    text: text.clone(), r: color.0, g: color.1, b: color.2
                },
                Some(Avatar::Image(_)) => AvatarJson::GeneratedFromFace,
            },
            role: match p.role {
                UserRole::Owner => UserRoleJson::Owner,
                UserRole::Adult => UserRoleJson::Adult,
                UserRole::Child => UserRoleJson::Child,
                UserRole::Guest => UserRoleJson::Guest,
                UserRole::Managed => UserRoleJson::Managed,
            },
            face_enrolled: p.biometrics.face,
            face_angles: p.biometrics.face_angles,
            voice_enrolled: p.biometrics.voice,
            voice_phrases: p.biometrics.voice_phrases,
            phone_paired: p.biometrics.phone_paired,
            phone_name: p.biometrics.phone_name.clone(),
            typing_pattern: p.biometrics.typing_pattern,
            custom_gesture: p.biometrics.custom_gesture,
            pin_set: p.biometrics.pin_set,
            recovery_key: p.biometrics.recovery_key,
            theme: p.preferences.theme.clone(),
            language: p.preferences.language.clone(),
            timezone: p.preferences.timezone.clone(),
            companion_name: p.preferences.companion_name.clone(),
            companion_voice: p.preferences.companion_voice.clone(),
            companion_personality: p.preferences.companion_personality.clone(),
            dominant_hand: format!("{:?}", p.preferences.dominant_hand),
            text_size: format!("{:?}", p.preferences.text_size),
            reduce_motion: p.preferences.reduce_motion,
            high_contrast: p.preferences.high_contrast,
            notification_level: format!("{:?}", p.preferences.notification_level),
            created_at: p.created_at,
            last_active_at: p.last_active_at,
            login_count: p.login_count,
        }
    }

    pub fn into_profile(self) -> UserProfile {
        UserProfile {
            id: UserId(self.id),
            name: self.name,
            display_name: self.display_name.clone(),
            avatar: Some(match self.avatar {
                AvatarJson::GeneratedFromFace => Avatar::GeneratedFromFace,
                AvatarJson::Emoji { emoji } => Avatar::Emoji(emoji),
                AvatarJson::Initials { text, r, g, b } => Avatar::Initials { text, color: (r, g, b) },
            }),
            role: match self.role {
                UserRoleJson::Owner => UserRole::Owner,
                UserRoleJson::Adult => UserRole::Adult,
                UserRoleJson::Child => UserRole::Child,
                UserRoleJson::Guest => UserRole::Guest,
                UserRoleJson::Managed => UserRole::Managed,
            },
            biometrics: EnrolledBiometrics {
                face: self.face_enrolled,
                face_angles: self.face_angles,
                voice: self.voice_enrolled,
                voice_phrases: self.voice_phrases,
                phone_paired: self.phone_paired,
                phone_name: self.phone_name,
                typing_pattern: self.typing_pattern,
                custom_gesture: self.custom_gesture,
                pin_set: self.pin_set,
                recovery_key: self.recovery_key,
            },
            preferences: UserPreferences {
                theme: self.theme,
                language: self.language,
                timezone: self.timezone,
                companion_name: self.companion_name,
                companion_voice: self.companion_voice,
                companion_personality: self.companion_personality,
                dominant_hand: if self.dominant_hand == "Left" { Hand::Left } else { Hand::Right },
                text_size: match self.text_size.as_str() {
                    "Small" => TextSize::Small,
                    "Large" => TextSize::Large,
                    "ExtraLarge" => TextSize::ExtraLarge,
                    _ => TextSize::Medium,
                },
                reduce_motion: self.reduce_motion,
                high_contrast: self.high_contrast,
                notification_level: match self.notification_level.as_str() {
                    "Important" => NotificationLevel::Important,
                    "Urgent" => NotificationLevel::Urgent,
                    "None" => NotificationLevel::None,
                    _ => NotificationLevel::All,
                },
            },
            created_at: self.created_at,
            last_active_at: self.last_active_at,
            login_count: self.login_count,
        }
    }
}
