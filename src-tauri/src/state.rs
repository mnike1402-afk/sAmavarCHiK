use samavarchik::apps::{AppEntry, build_app_catalog};
use samavarchik::backend::{AppBackend, MockBackend, WindowsBackend};
use samavarchik::core::Tweak;
use samavarchik::platform::{ElevationStatus, WindowsVersion, is_elevated};
use samavarchik::tweaks::build_tweak_catalog;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub struct AppStateInner {
    pub os: WindowsVersion,
    pub elevation: ElevationStatus,
    pub mock_mode: bool,
    pub backend: Arc<dyn AppBackend>,
    pub tweak_catalog: Vec<Box<dyn Tweak>>,
    pub app_catalog: Vec<AppEntry>,
    pub cancel_flag: Arc<AtomicBool>,
    pub task_seq: AtomicU64,
}

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<AppStateInner>,
}

impl AppState {
    pub fn from_env() -> anyhow::Result<Self> {
        let mock_mode = std::env::var("SAMAVARCHIK_MOCK")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"));

        if mock_mode {
            let os = WindowsVersion::detect().unwrap_or_else(|_| {
                WindowsVersion::from_parts(
                    10,
                    0,
                    26200,
                    0,
                    "25H2".to_string(),
                    "Professional".to_string(),
                )
            });
            return Ok(Self::new_with_backend(
                os,
                ElevationStatus::Elevated,
                true,
                Arc::new(MockBackend::new()),
            ));
        }

        let os = WindowsVersion::detect()?;
        let elevation = is_elevated().unwrap_or(ElevationStatus::NotElevated);
        Ok(Self::new_with_backend(
            os,
            elevation,
            false,
            Arc::new(WindowsBackend::new()),
        ))
    }

    pub fn new_mock(os: WindowsVersion, backend: Arc<MockBackend>) -> Self {
        Self::new_with_backend(os, ElevationStatus::Elevated, true, backend)
    }

    pub fn new_with_backend(
        os: WindowsVersion,
        elevation: ElevationStatus,
        mock_mode: bool,
        backend: Arc<dyn AppBackend>,
    ) -> Self {
        Self {
            inner: Arc::new(AppStateInner {
                os,
                elevation,
                mock_mode,
                backend,
                tweak_catalog: build_tweak_catalog(),
                app_catalog: build_app_catalog(),
                cancel_flag: Arc::new(AtomicBool::new(false)),
                task_seq: AtomicU64::new(1),
            }),
        }
    }
}

impl AppStateInner {
    pub fn next_task(&self) -> (u64, Arc<AtomicBool>) {
        self.cancel_flag.store(false, Ordering::Relaxed);
        let id = self.task_seq.fetch_add(1, Ordering::Relaxed);
        (id, Arc::clone(&self.cancel_flag))
    }

    pub fn cancel_current(&self) -> bool {
        self.cancel_flag.swap(true, Ordering::Relaxed);
        true
    }

    pub fn resolve_tweak_id(&self, id: &str) -> Option<&'static str> {
        self.tweak_catalog
            .iter()
            .find(|t| t.id() == id)
            .map(|t| t.id())
    }

    pub fn resolve_app_ids(&self, ids: &[String]) -> Vec<&'static str> {
        ids.iter()
            .filter_map(|raw| {
                self.app_catalog
                    .iter()
                    .find(|a| a.winget_id.eq_ignore_ascii_case(raw))
                    .map(|a| a.winget_id)
            })
            .collect()
    }
}
