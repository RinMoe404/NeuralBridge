use gpui_kit::{component::label::Label, *};

use neuralbridge_core::compat::{self, SupportStatus};
use neuralbridge_core::config::{ConfigStore, DataPaths};
use neuralbridge_core::deploy::DeploymentService;
use neuralbridge_core::games;
use neuralbridge_core::hardware;
use neuralbridge_core::i18n::Localizer;
use neuralbridge_core::jobs::JobManager;
use neuralbridge_core::providers::{ProviderManager, ProviderState};

struct Dashboard {
    localizer: Localizer,
    gpu: String,
    compatibility: String,
    games: String,
    providers: String,
    deployments: String,
    jobs: String,
    data_dir: String,
}

impl Dashboard {
    fn load() -> Self {
        let fallback = Localizer::new(None);
        let paths = match DataPaths::resolve(None) {
            Ok(paths) => paths,
            Err(error) => {
                return Self {
                    localizer: fallback,
                    gpu: error.to_string(),
                    compatibility: String::new(),
                    games: String::new(),
                    providers: String::new(),
                    deployments: String::new(),
                    jobs: String::new(),
                    data_dir: String::new(),
                };
            }
        };
        let config = ConfigStore::new(paths.clone()).load().unwrap_or_default();
        let localizer = Localizer::new(Some(&config.language));

        let snapshot = hardware::load_snapshot(&paths).ok().flatten();
        let gpu = snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.primary_gpu())
            .map(|gpu| {
                format!(
                    "{} · {} · {} · driver {}",
                    gpu.name,
                    localizer.t(gpu.architecture.i18n_key()),
                    gpu.sm.as_deref().unwrap_or("SM ?"),
                    gpu.driver_version
                )
            })
            .unwrap_or_else(|| localizer.t("gui.notDetected"));

        let compatibility = snapshot
            .as_ref()
            .and_then(|snapshot| compat::evaluate_feature(snapshot, "dlss5_nr"))
            .map(|result| {
                format!(
                    "{} · {}",
                    localizer.t(result.status.i18n_key()),
                    result.reasons.first().cloned().unwrap_or_default()
                )
            })
            .unwrap_or_else(|| localizer.t("gui.notDetected"));

        let games = games::load_index(&paths)
            .ok()
            .flatten()
            .map(|index| index.games.len().to_string())
            .unwrap_or_else(|| localizer.t("gui.notDetected"));

        let provider_state = ProviderState::load(&paths).ok();
        let manager = ProviderManager::new(paths.clone());
        let providers = provider_state
            .as_ref()
            .map(|state| {
                let healthy = state
                    .providers
                    .iter()
                    .filter(|installed| {
                        manager
                            .health(&installed.id)
                            .map(|health| health.ok)
                            .unwrap_or(false)
                    })
                    .count();
                format!("{} / {} healthy", healthy, state.providers.len())
            })
            .unwrap_or_else(|| "0 / 0 healthy".to_string());

        let deployments = DeploymentService::new(paths.clone())
            .status()
            .map(|reports| {
                let healthy = reports.iter().filter(|report| report.healthy()).count();
                format!("{} / {} verified", healthy, reports.len())
            })
            .unwrap_or_else(|_| "0 / 0 verified".to_string());

        let jobs = JobManager::new(paths.clone())
            .list()
            .map(|jobs| {
                let active = jobs
                    .iter()
                    .filter(|job| {
                        matches!(
                            job.state,
                            neuralbridge_core::jobs::JobState::Queued
                                | neuralbridge_core::jobs::JobState::Running
                        )
                    })
                    .count();
                format!("{active} active / {} total", jobs.len())
            })
            .unwrap_or_else(|_| "0 active / 0 total".to_string());

        Self {
            localizer,
            gpu,
            compatibility,
            games,
            providers,
            deployments,
            jobs,
            data_dir: paths.root().display().to_string(),
        }
    }

    fn row(&self, key: &str, value: &str) -> impl IntoElement {
        div()
            .flex()
            .gap_2()
            .child(
                Label::new(key.to_string())
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(Label::new(value.to_string()).text_size(px(13.0)))
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .child(
                Label::new(self.localizer.t("gui.title"))
                    .text_size(px(30.0))
                    .font_weight(FontWeight::BOLD),
            )
            .child(
                Label::new(self.localizer.t("gui.subtitle"))
                    .text_size(px(14.0))
                    .secondary(self.localizer.t1("app.version", env!("CARGO_PKG_VERSION"))),
            )
            .child(div().h_px().my_2())
            .child(self.row(&self.localizer.t("gui.gpu"), &self.gpu))
            .child(self.row(&self.localizer.t("gui.compatibility"), &self.compatibility))
            .child(self.row(&self.localizer.t("gui.games"), &self.games))
            .child(self.row(&self.localizer.t("gui.providers"), &self.providers))
            .child(self.row(&self.localizer.t("gui.deployments"), &self.deployments))
            .child(self.row(&self.localizer.t("gui.jobs"), &self.jobs))
            .child(self.row(&self.localizer.t("gui.dataDir"), &self.data_dir))
            .child(div().h_px().my_2())
            .child(Label::new(self.localizer.t("gui.refreshHint")).text_size(px(12.0)))
    }
}

actions!(neuralbridge, [Quit]);

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| Dashboard::load())
            })
            .detach_and_log_err(cx);
        });
}
