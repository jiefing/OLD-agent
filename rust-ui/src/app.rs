use crate::core_client::CoreClient;
use crate::dialogs;
use crate::types::*;
use crate::win98;
use chrono::{DateTime, Local, TimeZone};
use egui::{Color32, RichText, ScrollArea, Sense, Stroke, TextEdit, Vec2};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Providers,
    Proxy,
    Appearance,
    Skills,
    Mcp,
    Data,
}

#[derive(Debug, Clone)]
pub struct LiveTool {
    pub id: String,
    pub name: String,
    pub arguments: Value,
    pub status: ToolStatus,
    pub result_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolStatus {
    Running,
    Done,
    Error,
}

#[derive(Debug, Clone)]
pub struct UiError {
    pub code: String,
    pub message: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]
pub enum PendingOp {
    AppInfo,
    ProvidersList,
    ProvidersPresets,
    ModelsList,
    ProjectsList,
    SessionsList,
    SkillsList,
    McpList,
    ApprovalsList,
    SessionOpen,
    SessionCreate,
    SessionSnapshot,
    SessionModel,
    SessionSend,
    SessionCompact,
    ProjectSelect,
    ProviderSave(String),
    ProviderRemove,
    ProviderTest,
    ProviderFetchModels,
    ProxyGet,
    ProxySave,
    ProxyTest,
    UiGet,
    UiSave,
    SkillImport,
    SkillEnable,
    SkillRemove,
    SkillRead(String),
    McpSave(String),
    McpRemove,
    McpImport,
    McpTest(String),
    SessionRelocate,
    RunStop,
    ApprovalRespond(String),
}

pub struct ProviderFormState {
    pub selected_id: Option<String>,
    pub draft: Option<ProviderItem>,
    pub api_key_input: String,
    pub clear_api_key: bool,
    pub preset_search: String,
    pub status_msg: String,
    pub status_is_err: bool,
    pub testing: bool,
    pub fetching_models: bool,
    pub fetched_models: Vec<ModelConfig>,
    pub fetched_picker_open: bool,
    pub fetched_search: String,
    pub fetched_selected: HashSet<String>,
}

impl Default for ProviderFormState {
    fn default() -> Self {
        Self {
            selected_id: None,
            draft: None,
            api_key_input: String::new(),
            clear_api_key: false,
            preset_search: String::new(),
            status_msg: String::new(),
            status_is_err: false,
            testing: false,
            fetching_models: false,
            fetched_models: Vec::new(),
            fetched_picker_open: false,
            fetched_search: String::new(),
            fetched_selected: HashSet::new(),
        }
    }
}

pub struct McpFormState {
    pub selected_id: Option<String>,
    pub draft: Option<McpItem>,
    pub args_text: String,
    pub secrets_text: String,
    pub clear_secrets: bool,
    pub discovered_tools: Vec<McpDiscoveredTool>,
    pub status_msg: String,
    pub status_is_err: bool,
    pub testing: bool,
    pub json_import_open: bool,
    pub json_import_text: String,
}

impl Default for McpFormState {
    fn default() -> Self {
        Self {
            selected_id: None,
            draft: None,
            args_text: String::new(),
            secrets_text: String::new(),
            clear_secrets: false,
            discovered_tools: Vec::new(),
            status_msg: String::new(),
            status_is_err: false,
            testing: false,
            json_import_open: false,
            json_import_text: String::new(),
        }
    }
}

pub struct ScreenshotTour {
    pub dir: std::path::PathBuf,
    pub stage: usize,
    pub wait_frames: u32,
    pub awaiting_image: bool,
    pub pending_filename: String,
}

#[derive(Default)]
pub struct ProxyFormState {
    pub enabled: bool,
    pub url: String,
    pub status_msg: String,
    pub status_is_err: bool,
    pub testing: bool,
}

pub struct Agent98App {
    pub core: CoreClient,
    pub pending: HashMap<u64, PendingOp>,

    pub app_info: Option<AppInfo>,
    pub providers: Vec<ProviderItem>,
    pub presets: Vec<ProviderItem>,
    pub models: Vec<ModelListItem>,
    pub projects: Vec<String>,
    pub skills: Vec<SkillItem>,
    pub mcps: Vec<McpItem>,
    pub sessions: Vec<SessionInfo>,

    pub selected_project: String,
    pub selected_model_key: String,
    pub active_session: Option<SessionInfo>,
    pub messages: Vec<ChatMessage>,
    pub compactions: Vec<CompactionEntry>,
    pub usage_totals: Option<UsageCounts>,
    pub run_state: String,
    pub current_run_id: String,
    pub streaming_text: String,
    pub live_tools: BTreeMap<String, LiveTool>,
    pub expanded_tools: HashSet<String>,
    pub approvals: Vec<ApprovalRequest>,
    pub errors: Vec<UiError>,
    pub auto_opened_initial: bool,

    pub composer_text: String,
    pub scroll_to_bottom: bool,
    pub toast: Option<(String, std::time::Instant)>,

    // Dialog states
    pub open_menu: Option<String>,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub provider_form: ProviderFormState,
    pub proxy_form: ProxyFormState,
    pub skill_status_msg: String,
    pub skill_status_err: bool,
    pub skill_reader: Option<(String, String)>,
    pub mcp_form: McpFormState,

    pub session_mgr_open: bool,
    pub session_filter_project: bool,
    pub compact_dialog_open: bool,
    pub compact_instructions: String,
    pub help_guide_open: bool,
    pub about_open: bool,
    pub screenshot_tour: Option<ScreenshotTour>,
    pub deferred_events: Vec<egui::Event>,
    pub chat_rect: egui::Rect,
    pub chat_content_origin: egui::Pos2,
    pub sel_anchor_content: Option<egui::Pos2>,
    pub sel_head_content: Option<egui::Pos2>,
    pub post_menu_ignore_frames: u8,
    pub transcript_all_selected: bool,
    pub composer_has_focus: bool,
    pub chat_background: String,
}

impl Agent98App {
    pub fn new(core: CoreClient) -> Self {
        let mut app = Self {
            core,
            pending: HashMap::new(),
            app_info: None,
            providers: Vec::new(),
            presets: Vec::new(),
            models: Vec::new(),
            projects: Vec::new(),
            skills: Vec::new(),
            mcps: Vec::new(),
            sessions: Vec::new(),
            selected_project: String::new(),
            selected_model_key: String::new(),
            active_session: None,
            messages: Vec::new(),
            compactions: Vec::new(),
            usage_totals: None,
            run_state: "idle".to_string(),
            current_run_id: String::new(),
            streaming_text: String::new(),
            live_tools: BTreeMap::new(),
            expanded_tools: HashSet::new(),
            approvals: Vec::new(),
            errors: Vec::new(),
            auto_opened_initial: false,
            composer_text: String::new(),
            scroll_to_bottom: false,
            toast: None,
            open_menu: None,
            settings_open: false,
            settings_tab: SettingsTab::Providers,
            provider_form: ProviderFormState::default(),
            proxy_form: ProxyFormState::default(),
            skill_status_msg: String::new(),
            skill_status_err: false,
            skill_reader: None,
            mcp_form: McpFormState::default(),
            session_mgr_open: false,
            session_filter_project: false,
            compact_dialog_open: false,
            compact_instructions: String::new(),
            help_guide_open: false,
            about_open: false,
            screenshot_tour: None,
            deferred_events: Vec::new(),
            chat_rect: egui::Rect::NOTHING,
            chat_content_origin: egui::Pos2::ZERO,
            sel_anchor_content: None,
            sel_head_content: None,
            post_menu_ignore_frames: 0,
            transcript_all_selected: false,
            composer_has_focus: false,
            chat_background: "white".to_string(),
        };
        app.refresh_all();
        app.call_core("providers.presets", json!({}), PendingOp::ProvidersPresets);
        app
    }

    pub fn enable_screenshot_tour(&mut self, dir: std::path::PathBuf) {
        let _ = std::fs::create_dir_all(&dir);
        self.screenshot_tour = Some(ScreenshotTour {
            dir,
            stage: 0,
            wait_frames: 15,
            awaiting_image: false,
            pending_filename: String::new(),
        });
    }

    fn step_screenshot_tour(&mut self, ctx: &egui::Context) {
        // First check if a screenshot event arrived
        let captured = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });

        let Some(tour) = self.screenshot_tour.as_mut() else {
            return;
        };

        if tour.awaiting_image {
            if let Some(img) = captured {
                let path = tour.dir.join(&tour.pending_filename);
                if let Err(e) = save_color_image_png(&path, &img) {
                    eprintln!("[98agent] failed saving screenshot {}: {e}", path.display());
                } else {
                    println!("[98agent] saved screenshot: {}", path.display());
                }
                tour.awaiting_image = false;
                tour.stage += 1;
                tour.wait_frames = 5;
            }
            ctx.request_repaint();
            return;
        }

        if tour.wait_frames > 0 {
            tour.wait_frames -= 1;
            ctx.request_repaint();
            return;
        }

        let stage = tour.stage;
        match stage {
            0 => {
                // Stage 0: Wait until presets are loaded, open Settings dropdown, then wait 3 frames before capture
                if self.presets.is_empty() {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                    return;
                }
                self.open_menu = Some("settings".into());
                if let Some(t) = self.screenshot_tour.as_mut() {
                    t.stage = 1;
                    t.wait_frames = 3;
                }
                ctx.request_repaint();
            }
            1 => {
                tour.pending_filename = "01_main.png".into();
                tour.awaiting_image = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            2 => {
                // Stage 2: Open Settings -> Providers with SiliconFlow preset loaded
                self.open_menu = None;
                self.settings_open = true;
                self.settings_tab = SettingsTab::Providers;
                if let Some(sf) = self.presets.iter().find(|p| p.id == "siliconflow").cloned() {
                    self.provider_form.selected_id = Some(sf.id.clone());
                    self.provider_form.draft = Some(sf);
                }
                if let Some(t) = self.screenshot_tour.as_mut() {
                    t.stage = 3;
                    t.wait_frames = 4;
                }
                ctx.request_repaint();
            }
            3 => {
                tour.pending_filename = "02_settings_providers.png".into();
                tour.awaiting_image = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            4 => {
                self.settings_tab = SettingsTab::Proxy;
                if let Some(t) = self.screenshot_tour.as_mut() {
                    t.stage = 5;
                    t.wait_frames = 4;
                }
                ctx.request_repaint();
            }
            5 => {
                tour.pending_filename = "02b_settings_proxy.png".into();
                tour.awaiting_image = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            6 => {
                self.settings_tab = SettingsTab::Skills;
                if let Some(t) = self.screenshot_tour.as_mut() {
                    t.stage = 7;
                    t.wait_frames = 4;
                }
                ctx.request_repaint();
            }
            7 => {
                tour.pending_filename = "03_settings_skills.png".into();
                tour.awaiting_image = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            8 => {
                self.settings_tab = SettingsTab::Mcp;
                if let Some(t) = self.screenshot_tour.as_mut() {
                    t.stage = 9;
                    t.wait_frames = 4;
                }
                ctx.request_repaint();
            }
            9 => {
                tour.pending_filename = "04_settings_mcp.png".into();
                tour.awaiting_image = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            10 => {
                self.settings_tab = SettingsTab::Data;
                if let Some(t) = self.screenshot_tour.as_mut() {
                    t.stage = 11;
                    t.wait_frames = 4;
                }
                ctx.request_repaint();
            }
            11 => {
                tour.pending_filename = "05_settings_data.png".into();
                tour.awaiting_image = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            12 => {
                self.settings_open = false;
                self.session_mgr_open = true;
                if let Some(t) = self.screenshot_tour.as_mut() {
                    t.stage = 13;
                    t.wait_frames = 4;
                }
                ctx.request_repaint();
            }
            13 => {
                tour.pending_filename = "06_sessions.png".into();
                tour.awaiting_image = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            _ => {
                self.screenshot_tour = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub fn model_display_name_for(&self, provider_id: Option<&str>, model_id: Option<&str>) -> String {
        if let Some(mid) = model_id.filter(|s| !s.trim().is_empty()) {
            if let Some(pid) = provider_id.filter(|s| !s.trim().is_empty()) {
                if let Some(found) = self.models.iter().find(|x| x.provider_id == pid && x.id == mid) {
                    return clean_model_label(found.name.as_deref().unwrap_or(&found.id));
                }
            }
            if let Some(found) = self.models.iter().find(|x| x.id == mid) {
                return clean_model_label(found.name.as_deref().unwrap_or(&found.id));
            }
            return clean_model_label(mid);
        }
        self.current_model_display_name()
    }

    pub fn current_model_display_name(&self) -> String {
        let (pid, mid) = if let Some(s) = &self.active_session {
            (s.provider_id.as_str(), s.model_id.as_str())
        } else if let Some((p, m)) = Self::parse_model_key(&self.selected_model_key) {
            // Look up configured model display name
            if let Some(found) = self.models.iter().find(|x| x.provider_id == p && x.id == m) {
                return clean_model_label(found.name.as_deref().unwrap_or(&found.id));
            }
            return clean_model_label(&m);
        } else {
            return "OLD agent".to_string();
        };

        if let Some(found) = self.models.iter().find(|x| x.provider_id == pid && x.id == mid) {
            return clean_model_label(found.name.as_deref().unwrap_or(&found.id));
        }
        if !mid.is_empty() {
            return clean_model_label(mid);
        }
        "OLD agent".to_string()
    }

    pub fn format_full_transcript(&self) -> String {
        let mut out = Vec::new();
        for m in &self.messages {
            if m.role == "user" && !m.text.trim().is_empty() {
                out.push(format!("你:\n{}", m.text.trim_end()));
            } else if m.role == "assistant" && !m.text.trim().is_empty() {
                let speaker = self.model_display_name_for(m.provider.as_deref(), m.model.as_deref());
                out.push(format!("{speaker}:\n{}", m.text.trim_end()));
            }
        }
        if !self.streaming_text.trim().is_empty() {
            let speaker = self.current_model_display_name();
            out.push(format!("{speaker}:\n{}", self.streaming_text.trim_end()));
        }
        out.join("\n\n")
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.run_state.as_str(),
            "starting" | "running" | "compacting" | "stopping"
        )
    }

    pub fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), std::time::Instant::now()));
    }

    pub fn call_core(&mut self, method: &str, params: Value, op: PendingOp) {
        match self.core.send_request(method, params) {
            Ok(id) => {
                self.pending.insert(id, op);
            }
            Err(e) => {
                self.errors.push(UiError {
                    code: "TRANSPORT_ERROR".into(),
                    message: e,
                    timestamp: Local::now().timestamp_millis(),
                });
            }
        }
    }

    pub fn refresh_all(&mut self) {
        self.call_core("app.info", json!({}), PendingOp::AppInfo);
        self.call_core("providers.list", json!({}), PendingOp::ProvidersList);
        self.call_core("models.list", json!({}), PendingOp::ModelsList);
        self.call_core("projects.list", json!({}), PendingOp::ProjectsList);
        self.call_core("sessions.list", json!({}), PendingOp::SessionsList);
        self.call_core("skills.list", json!({}), PendingOp::SkillsList);
        self.call_core("mcp.list", json!({}), PendingOp::McpList);
        self.call_core("approvals.list", json!({}), PendingOp::ApprovalsList);
        self.call_core("proxy.get", json!({}), PendingOp::ProxyGet);
        self.call_core("ui.get", json!({}), PendingOp::UiGet);
    }

    pub fn format_model_key(provider_id: &str, model_id: &str) -> String {
        format!("{provider_id}::{model_id}")
    }

    pub fn parse_model_key(key: &str) -> Option<(String, String)> {
        let (p, m) = key.split_once("::")?;
        if p.is_empty() || m.is_empty() {
            return None;
        }
        Some((p.to_string(), m.to_string()))
    }

    pub fn pick_directory_and_select(&mut self) {
        if self.is_busy() {
            self.show_toast("任务运行中，请先停止后再切换项目");
            return;
        }
        let mut dialog = rfd::FileDialog::new().set_title("选择项目文件夹");
        if !self.selected_project.is_empty() {
            dialog = dialog.set_directory(&self.selected_project);
        }
        if let Some(dir) = dialog.pick_folder() {
            let path = dir.to_string_lossy().to_string();
            self.select_project(path);
        }
    }

    pub fn select_project(&mut self, path: String) {
        if self.is_busy() {
            self.show_toast("任务运行中，请先停止后再切换项目");
            return;
        }
        self.call_core("projects.select", json!({ "path": path }), PendingOp::ProjectSelect);
    }

    pub fn create_session_for_project(&mut self, project: String) {
        if self.is_busy() {
            self.show_toast("任务运行中，请先停止后再新建会话");
            return;
        }
        let chosen = Self::parse_model_key(&self.selected_model_key).or_else(|| {
            self.models
                .first()
                .map(|m| (m.provider_id.clone(), m.id.clone()))
        });
        let Some((provider_id, model_id)) = chosen else {
            self.show_toast("请先在“设置 → 提供商”中配置模型");
            self.settings_open = true;
            self.settings_tab = SettingsTab::Providers;
            return;
        };
        self.call_core(
            "sessions.create",
            json!({ "project": project, "providerId": provider_id, "modelId": model_id }),
            PendingOp::SessionCreate,
        );
    }

    pub fn open_session(&mut self, id: String) {
        if self.is_busy() {
            self.show_toast("任务运行中，请先停止后再切换会话");
            return;
        }
        self.call_core("sessions.open", json!({ "id": id }), PendingOp::SessionOpen);
    }

    pub fn switch_model(&mut self, key: String) {
        let Some((provider_id, model_id)) = Self::parse_model_key(&key) else {
            return;
        };
        self.selected_model_key = key;
        if self.active_session.is_none() {
            return;
        }
        if self.is_busy() {
            self.show_toast("任务运行中，请先停止后再切换模型");
            return;
        }
        self.call_core(
            "session.model",
            json!({ "providerId": provider_id, "modelId": model_id }),
            PendingOp::SessionModel,
        );
    }

    pub fn relocate_session(&mut self, session_id: String, default_dir: Option<&str>) {
        if self.is_busy() {
            self.show_toast("任务运行中，请先停止后再重定位项目");
            return;
        }
        let mut dialog = rfd::FileDialog::new().set_title("选择迁移后的项目文件夹");
        if let Some(d) = default_dir {
            dialog = dialog.set_directory(d);
        }
        if let Some(dir) = dialog.pick_folder() {
            let path = dir.to_string_lossy().to_string();
            self.call_core(
                "sessions.relocate",
                json!({ "id": session_id, "project": path }),
                PendingOp::SessionRelocate,
            );
        }
    }

    pub fn open_in_explorer(path: &str) {
        #[cfg(windows)]
        {
            let _ = Command::new("explorer.exe").arg(path).spawn();
        }
    }

    fn send_message(&mut self) {
        let text = self.composer_text.trim().to_string();
        if text.is_empty() || self.is_busy() {
            return;
        }
        if self.models.is_empty() {
            self.show_toast("请先配置模型提供商");
            self.settings_open = true;
            self.settings_tab = SettingsTab::Providers;
            return;
        }
        if self.active_session.is_none() {
            if self.selected_project.is_empty() {
                self.pick_directory_and_select();
                return;
            }
            self.create_session_for_project(self.selected_project.clone());
            self.show_toast("已为您新建会话，请再次按发送");
            return;
        }

        self.composer_text.clear();
        self.errors.clear();
        self.streaming_text.clear();
        self.live_tools.clear();
        self.messages.push(ChatMessage {
            id: None,
            role: "user".into(),
            text: text.clone(),
            timestamp: Some(Local::now().timestamp_millis()),
            model: None,
            provider: None,
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
            is_error: None,
            stop_reason: None,
            usage: None,
        });
        self.run_state = "starting".into();
        self.scroll_to_bottom = true;
        self.call_core("session.send", json!({ "text": text }), PendingOp::SessionSend);
    }

    fn stop_run(&mut self) {
        if !self.is_busy() {
            return;
        }
        self.run_state = "stopping".into();
        self.call_core("run.stop", json!({}), PendingOp::RunStop);
    }

    pub fn start_compact(&mut self, instructions: String) {
        if self.active_session.is_none() {
            self.show_toast("请先新建或打开会话");
            return;
        }
        if self.is_busy() {
            self.show_toast("任务正在运行中");
            return;
        }
        self.run_state = "compacting".into();
        self.call_core(
            "session.compact",
            json!({ "instructions": instructions }),
            PendingOp::SessionCompact,
        );
    }

    fn apply_snapshot(&mut self, snap: SessionSnapshot) {
        self.active_session = Some(snap.info.clone());
        self.selected_project = snap.info.project.clone();
        self.selected_model_key = Self::format_model_key(&snap.info.provider_id, &snap.info.model_id);
        self.messages = snap.messages;
        self.compactions = snap.compactions;
        self.usage_totals = snap.usage.totals;
        self.streaming_text.clear();
        self.live_tools.clear();
        if !snap.running && self.is_busy() {
            self.run_state = "idle".into();
        }
        self.scroll_to_bottom = true;
    }

    fn poll_core(&mut self) {
        while let Some(msg) = self.core.try_recv() {
            match msg {
                CoreMessage::Response { id, result } => {
                    if let Some(op) = self.pending.remove(&id) {
                        self.handle_response(op, result);
                    }
                }
                CoreMessage::Event(ev) => self.handle_event(ev),
                CoreMessage::Disconnected(detail) => {
                    self.run_state = "failed".into();
                    self.errors.push(UiError {
                        code: "CORE_DISCONNECTED".into(),
                        message: if detail.is_empty() {
                            "核心进程已意外断开连接".into()
                        } else {
                            format!("核心进程已断开：\n{detail}")
                        },
                        timestamp: Local::now().timestamp_millis(),
                    });
                }
            }
        }
    }

    fn handle_response(&mut self, op: PendingOp, result: Result<Value, RpcError>) {
        match (op, result) {
            (PendingOp::AppInfo, Ok(v)) => {
                if let Ok(info) = serde_json::from_value::<AppInfo>(v) {
                    self.app_info = Some(info);
                }
            }
            (PendingOp::ProvidersList, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<ProviderItem>>(v) {
                    self.providers = list;
                    if self.provider_form.selected_id.is_none() {
                        if let Some(first) = self.providers.first() {
                            self.provider_form.selected_id = Some(first.id.clone());
                            self.provider_form.draft = Some(first.clone());
                        }
                    } else if let Some(sel) = &self.provider_form.selected_id {
                        if let Some(found) = self.providers.iter().find(|p| &p.id == sel) {
                            if !self.settings_open {
                                self.provider_form.draft = Some(found.clone());
                            }
                        }
                    }
                }
            }
            (PendingOp::ProvidersPresets, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<ProviderItem>>(v) {
                    self.presets = list;
                }
            }
            (PendingOp::ModelsList, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<ModelListItem>>(v) {
                    self.models = list;
                    if self.selected_model_key.is_empty() {
                        if let Some(m) = self.models.first() {
                            self.selected_model_key = Self::format_model_key(&m.provider_id, &m.id);
                        }
                    }
                }
            }
            (PendingOp::ProjectsList, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<String>>(v) {
                    self.projects = list;
                    if self.selected_project.is_empty() {
                        if let Some(p) = self.projects.first() {
                            self.selected_project = p.clone();
                        }
                    }
                }
            }
            (PendingOp::SessionsList, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<SessionInfo>>(v) {
                    self.sessions = list;
                    if let Some(active) = &self.active_session {
                        if let Some(updated) = self.sessions.iter().find(|s| s.id == active.id) {
                            self.active_session = Some(updated.clone());
                        }
                    } else if !self.auto_opened_initial && !self.sessions.is_empty() {
                        self.auto_opened_initial = true;
                        let mut sorted = self.sessions.clone();
                        sorted.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                        if let Some(latest) = sorted.first() {
                            self.open_session(latest.id.clone());
                        }
                    }
                }
            }
            (PendingOp::SkillsList, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<SkillItem>>(v) {
                    self.skills = list;
                }
            }
            (PendingOp::McpList, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<McpItem>>(v) {
                    self.mcps = list;
                    if self.mcp_form.selected_id.is_none() {
                        if let Some(first) = self.mcps.first() {
                            self.select_mcp_into_form(first.clone());
                        }
                    }
                }
            }
            (PendingOp::ApprovalsList, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<ApprovalRequest>>(v) {
                    self.approvals = list;
                }
            }
            (PendingOp::ProxyGet, Ok(v)) => {
                if let Ok(cfg) = serde_json::from_value::<ProxyConfig>(v) {
                    self.proxy_form.enabled = cfg.enabled;
                    self.proxy_form.url = cfg.url;
                }
            }
            (PendingOp::UiGet, Ok(v)) | (PendingOp::UiSave, Ok(v)) => {
                if let Ok(cfg) = serde_json::from_value::<UiConfig>(v) {
                    self.chat_background = cfg.chat_background;
                }
            }
            (PendingOp::ProxySave, Ok(v)) => {
                if let Ok(cfg) = serde_json::from_value::<ProxyConfig>(v) {
                    self.proxy_form.enabled = cfg.enabled;
                    self.proxy_form.url = cfg.url.clone();
                    self.proxy_form.status_msg = if cfg.enabled {
                        format!("网络代理已启用并保存（{}）。", cfg.url)
                    } else {
                        "已保存设置（全局网络代理当前处于关闭状态）。".into()
                    };
                    self.proxy_form.status_is_err = false;
                    self.show_toast("代理设置已保存");
                }
            }
            (PendingOp::ProxySave, Err(e)) => {
                self.proxy_form.status_msg = format!("保存失败 ({})：{}", e.code, e.message);
                self.proxy_form.status_is_err = true;
            }
            (PendingOp::ProxyTest, Ok(v)) => {
                self.proxy_form.testing = false;
                let host = v.get("host").and_then(|x| x.as_str()).unwrap_or("");
                let port = v.get("port").and_then(|x| x.as_u64()).unwrap_or(0);
                self.proxy_form.status_msg = format!("代理端口连通成功 ({host}:{port})！");
                self.proxy_form.status_is_err = false;
            }
            (PendingOp::ProxyTest, Err(e)) => {
                self.proxy_form.testing = false;
                self.proxy_form.status_msg = format!("代理测试失败：{}", e.message);
                self.proxy_form.status_is_err = true;
            }
            (PendingOp::ProjectSelect, Ok(v)) => {
                if let Some(path) = v.get("path").and_then(|x| x.as_str()) {
                    let path = path.to_string();
                    self.selected_project = path.clone();
                    self.refresh_all();
                    if let Some(active) = &self.active_session {
                        if active.project != path {
                            let mut matches: Vec<SessionInfo> = self
                                .sessions
                                .iter()
                                .filter(|s| s.project == path)
                                .cloned()
                                .collect();
                            matches.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                            if let Some(s) = matches.first() {
                                self.open_session(s.id.clone());
                                self.show_toast("已切换到该项目的最近会话");
                            } else if !self.models.is_empty() {
                                self.create_session_for_project(path);
                                self.show_toast("已为新项目创建独立会话");
                            } else {
                                self.active_session = None;
                                self.messages.clear();
                                self.compactions.clear();
                                self.usage_totals = None;
                                self.show_toast("已切换项目，请先配置模型");
                            }
                            return;
                        }
                    }
                    self.show_toast(format!("已选择项目：{path}"));
                }
            }
            (PendingOp::SessionCreate, Ok(v)) => {
                if let Ok(info) = serde_json::from_value::<SessionInfo>(v) {
                    self.errors.clear();
                    self.selected_project = info.project.clone();
                    self.selected_model_key = Self::format_model_key(&info.provider_id, &info.model_id);
                    self.active_session = Some(info);
                    self.messages.clear();
                    self.compactions.clear();
                    self.usage_totals = None;
                    self.streaming_text.clear();
                    self.live_tools.clear();
                    self.run_state = "idle".into();
                    self.refresh_all();
                    self.show_toast("已新建会话");
                }
            }
            (PendingOp::SessionOpen | PendingOp::SessionSnapshot, Ok(v)) => {
                if let Ok(snap) = serde_json::from_value::<SessionSnapshot>(v) {
                    self.apply_snapshot(snap);
                }
            }
            (PendingOp::SessionModel, Ok(v)) => {
                if let Ok(info) = serde_json::from_value::<SessionInfo>(v) {
                    self.show_toast(format!("已切换模型为 {}", info.model_id));
                    self.active_session = Some(info);
                    self.refresh_all();
                }
            }
            (PendingOp::SessionSend | PendingOp::SessionCompact, Ok(v)) => {
                if let Some(run_id) = v.get("runId").and_then(|x| x.as_str()) {
                    self.current_run_id = run_id.to_string();
                }
            }
            (PendingOp::ProviderSave(saved_id), Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<ProviderItem>>(v) {
                    self.providers = list;
                    self.provider_form.selected_id = Some(saved_id.clone());
                    if let Some(p) = self.providers.iter().find(|x| x.id == saved_id) {
                        self.provider_form.draft = Some(p.clone());
                    }
                    self.provider_form.api_key_input.clear();
                    self.provider_form.clear_api_key = false;
                    self.provider_form.status_msg = "提供商配置已保存，模型切换列表已同步更新。".into();
                    self.provider_form.status_is_err = false;
                    self.show_toast("提供商已保存");
                    self.refresh_all();
                }
            }
            (PendingOp::ProviderRemove, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<ProviderItem>>(v) {
                    self.providers = list;
                    self.provider_form.selected_id = self.providers.first().map(|p| p.id.clone());
                    self.provider_form.draft = self.providers.first().cloned();
                    self.provider_form.status_msg = "已删除提供商（历史会话记录已保留）。".into();
                    self.provider_form.status_is_err = false;
                    self.show_toast("已删除提供商");
                    self.refresh_all();
                }
            }
            (PendingOp::ProviderTest, Ok(v)) => {
                self.provider_form.testing = false;
                let u_str = v.get("usage").map(|u| {
                    let i = u.get("input").and_then(|x| x.as_u64()).unwrap_or(0);
                    let o = u.get("output").and_then(|x| x.as_u64()).unwrap_or(0);
                    format!("（输入 {i} / 输出 {o} tokens）")
                }).unwrap_or_default();
                self.provider_form.status_msg = format!("连接测试成功！模型正常响应 {u_str}");
                self.provider_form.status_is_err = false;
            }
            (PendingOp::ProviderTest, Err(e)) => {
                self.provider_form.testing = false;
                let hint = classify_connection_error(&e.code, &e.message);
                self.provider_form.status_msg = format!("{hint}\n详细信息：{}", e.message);
                self.provider_form.status_is_err = true;
            }
            (PendingOp::ProviderFetchModels, Ok(v)) => {
                self.provider_form.fetching_models = false;
                if let Some(arr) = v.get("models") {
                    if let Ok(models) = serde_json::from_value::<Vec<ModelConfig>>(arr.clone()) {
                        let count = models.len();
                        let existing_ids: HashSet<String> = self
                            .provider_form
                            .draft
                            .as_ref()
                            .map(|d| d.models.iter().map(|m| m.id.clone()).collect())
                            .unwrap_or_default();
                        self.provider_form.fetched_selected.clear();
                        for m in &models {
                            if existing_ids.contains(&m.id) {
                                self.provider_form.fetched_selected.insert(m.id.clone());
                            }
                        }
                        self.provider_form.fetched_models = models;
                        self.provider_form.fetched_search.clear();
                        self.provider_form.fetched_picker_open = true;
                        self.provider_form.status_msg = format!("已在线获取到 {count} 个模型，请在弹窗中勾选需要导入的模型。");
                        self.provider_form.status_is_err = false;
                        return;
                    }
                }
                self.provider_form.status_msg = "未能解析模型列表响应。".into();
                self.provider_form.status_is_err = true;
            }
            (PendingOp::ProviderFetchModels, Err(e)) => {
                self.provider_form.fetching_models = false;
                let hint = classify_connection_error(&e.code, &e.message);
                self.provider_form.status_msg = format!("获取模型列表失败：{hint}\n详细信息：{}", e.message);
                self.provider_form.status_is_err = true;
            }
            (PendingOp::ProviderSave(_), Err(e)) | (PendingOp::ProviderRemove, Err(e)) => {
                self.provider_form.status_msg = format!("操作失败 ({})：{}", e.code, e.message);
                self.provider_form.status_is_err = true;
            }
            (PendingOp::SkillImport, Ok(v)) => {
                let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("新技能");
                self.skill_status_msg = format!("已导入技能“{name}”（默认禁用，勾选启用后生效）。");
                self.skill_status_err = false;
                self.call_core("skills.list", json!({}), PendingOp::SkillsList);
            }
            (PendingOp::SkillEnable | PendingOp::SkillRemove, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<SkillItem>>(v) {
                    self.skills = list;
                }
                self.skill_status_msg = "技能列表已更新。".into();
                self.skill_status_err = false;
            }
            (PendingOp::SkillRead(name), Ok(v)) => {
                if let Some(text) = v.as_str() {
                    self.skill_reader = Some((name, text.to_string()));
                }
            }
            (PendingOp::SkillImport | PendingOp::SkillEnable | PendingOp::SkillRemove | PendingOp::SkillRead(_), Err(e)) => {
                self.skill_status_msg = format!("操作失败：{}", e.message);
                self.skill_status_err = true;
            }
            (PendingOp::McpSave(saved_id), Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<McpItem>>(v) {
                    self.mcps = list;
                    if let Some(item) = self.mcps.iter().find(|x| x.id == saved_id).cloned() {
                        self.select_mcp_into_form(item);
                    }
                    self.mcp_form.status_msg = "MCP 配置已保存。".into();
                    self.mcp_form.status_is_err = false;
                    self.show_toast("MCP 配置已保存");
                }
            }
            (PendingOp::McpRemove, Ok(v)) => {
                if let Ok(list) = serde_json::from_value::<Vec<McpItem>>(v) {
                    self.mcps = list;
                    if let Some(first) = self.mcps.first().cloned() {
                        self.select_mcp_into_form(first);
                    } else {
                        self.mcp_form.selected_id = None;
                        self.mcp_form.draft = None;
                    }
                    self.mcp_form.status_msg = "已删除 MCP 服务。".into();
                    self.mcp_form.status_is_err = false;
                }
            }
            (PendingOp::McpImport, Ok(_)) => {
                self.mcp_form.json_import_open = false;
                self.mcp_form.json_import_text.clear();
                self.mcp_form.status_msg = "已导入 MCP 配置（默认禁用）。".into();
                self.mcp_form.status_is_err = false;
                self.call_core("mcp.list", json!({}), PendingOp::McpList);
            }
            (PendingOp::McpTest(_), Ok(v)) => {
                self.mcp_form.testing = false;
                if let Ok(tools) = serde_json::from_value::<Vec<McpDiscoveredTool>>(v) {
                    let count = tools.len();
                    self.mcp_form.discovered_tools = tools;
                    self.mcp_form.status_msg =
                        format!("连接成功！发现 {count} 个工具，请勾选允许的工具后点击“保存配置”。");
                    self.mcp_form.status_is_err = false;
                }
                self.call_core("mcp.list", json!({}), PendingOp::McpList);
            }
            (PendingOp::McpTest(_), Err(e)) => {
                self.mcp_form.testing = false;
                self.mcp_form.status_msg = format!("连接失败：{}", e.message);
                self.mcp_form.status_is_err = true;
                self.call_core("mcp.list", json!({}), PendingOp::McpList);
            }
            (PendingOp::McpSave(_) | PendingOp::McpRemove | PendingOp::McpImport, Err(e)) => {
                self.mcp_form.status_msg = format!("操作失败：{}", e.message);
                self.mcp_form.status_is_err = true;
            }
            (PendingOp::SessionRelocate, Ok(_)) => {
                self.show_toast("已更新会话项目路径");
                self.refresh_all();
                if let Some(s) = &self.active_session {
                    let id = s.id.clone();
                    self.call_core("session.snapshot", json!({ "id": id }), PendingOp::SessionSnapshot);
                }
            }
            (PendingOp::ApprovalRespond(id), Ok(_)) => {
                self.approvals.retain(|a| a.id != id);
            }
            (PendingOp::RunStop, Ok(_)) => {}
            (op, Err(e)) => {
                if matches!(op, PendingOp::SessionSend | PendingOp::SessionCompact) {
                    self.run_state = "failed".into();
                }
                self.errors.push(UiError {
                    code: e.code,
                    message: e.message,
                    timestamp: Local::now().timestamp_millis(),
                });
            }
        }
    }

    pub fn select_mcp_into_form(&mut self, item: McpItem) {
        self.mcp_form.selected_id = Some(item.id.clone());
        self.mcp_form.args_text = item.args.clone().unwrap_or_default().join("\n");
        self.mcp_form.secrets_text.clear();
        self.mcp_form.clear_secrets = false;
        self.mcp_form.discovered_tools.clear();
        self.mcp_form.draft = Some(item);
    }

    fn handle_event(&mut self, ev: CoreEvent) {
        if !ev.session_id.is_empty() {
            if let Some(active) = &self.active_session {
                if active.id != ev.session_id {
                    return;
                }
            }
        }

        match ev.event_type.as_str() {
            "run.state" => {
                if let Some(st) = ev.data.get("state").and_then(|x| x.as_str()) {
                    self.run_state = st.to_string();
                    if matches!(st, "completed" | "stopped" | "failed") {
                        self.current_run_id.clear();
                        self.approvals.clear();
                        if let Some(s) = &self.active_session {
                            let id = s.id.clone();
                            self.call_core("session.snapshot", json!({ "id": id }), PendingOp::SessionSnapshot);
                        }
                    }
                }
            }
            "text.delta" => {
                if let Some(delta) = ev.data.get("text").and_then(|x| x.as_str()) {
                    self.streaming_text.push_str(delta);
                    self.scroll_to_bottom = true;
                }
            }
            "message.completed" => {
                if let Some(msg_val) = ev.data.get("message") {
                    if let Ok(msg) = serde_json::from_value::<ChatMessage>(msg_val.clone()) {
                        if msg.role == "assistant" {
                            self.streaming_text.clear();
                            self.messages.push(msg);
                            self.scroll_to_bottom = true;
                        } else if msg.role == "toolResult" {
                            self.messages.push(msg);
                            self.scroll_to_bottom = true;
                        }
                    }
                }
            }
            "tool.started" => {
                if let Some(id) = ev.data.get("id").and_then(|x| x.as_str()) {
                    let name = ev.data.get("name").and_then(|x| x.as_str()).unwrap_or("tool").to_string();
                    let arguments = ev.data.get("arguments").cloned().unwrap_or(Value::Null);
                    self.live_tools.insert(
                        id.to_string(),
                        LiveTool {
                            id: id.to_string(),
                            name,
                            arguments,
                            status: ToolStatus::Running,
                            result_text: None,
                        },
                    );
                    self.scroll_to_bottom = true;
                }
            }
            "tool.completed" => {
                if let Some(id) = ev.data.get("id").and_then(|x| x.as_str()) {
                    let name = ev.data.get("name").and_then(|x| x.as_str()).unwrap_or("tool").to_string();
                    let is_err = ev.data.get("isError").and_then(|x| x.as_bool()).unwrap_or(false);
                    let result_text = extract_tool_result_text(ev.data.get("result"));
                    let entry = self.live_tools.entry(id.to_string()).or_insert_with(|| LiveTool {
                        id: id.to_string(),
                        name: name.clone(),
                        arguments: Value::Null,
                        status: ToolStatus::Done,
                        result_text: None,
                    });
                    entry.status = if is_err { ToolStatus::Error } else { ToolStatus::Done };
                    entry.result_text = Some(result_text);
                    self.scroll_to_bottom = true;
                }
            }
            "approval.requested" => {
                if let Ok(req) = serde_json::from_value::<ApprovalRequest>(ev.data) {
                    if !self.approvals.iter().any(|a| a.id == req.id) {
                        self.approvals.push(req);
                    }
                }
            }
            "approval.resolved" => {
                if let Some(id) = ev.data.get("id").and_then(|x| x.as_str()) {
                    self.approvals.retain(|a| a.id != id);
                }
            }
            "usage" => {
                if let Some(u) = ev.data.get("usage") {
                    if let Ok(counts) = serde_json::from_value::<UsageCounts>(u.clone()) {
                        let totals = self.usage_totals.get_or_insert(UsageCounts {
                            input: 0,
                            output: 0,
                            cache_read: 0,
                            cache_write: 0,
                        });
                        totals.input += counts.input;
                        totals.output += counts.output;
                        totals.cache_read += counts.cache_read;
                        totals.cache_write += counts.cache_write;
                    }
                }
            }
            "context.compacted" => {
                if let Some(err) = ev.data.get("error").and_then(|x| x.as_str()) {
                    if !err.is_empty() {
                        self.errors.push(UiError {
                            code: "COMPACT_ERROR".into(),
                            message: err.to_string(),
                            timestamp: Local::now().timestamp_millis(),
                        });
                    }
                } else if !ev.data.get("aborted").and_then(|x| x.as_bool()).unwrap_or(false) {
                    self.show_toast("上下文压缩完成");
                }
                if let Some(s) = &self.active_session {
                    let id = s.id.clone();
                    self.call_core("session.snapshot", json!({ "id": id }), PendingOp::SessionSnapshot);
                }
            }
            "error" => {
                let code = ev.data.get("code").and_then(|x| x.as_str()).unwrap_or("ERROR").to_string();
                let message = ev.data.get("message").and_then(|x| x.as_str()).unwrap_or("发生未知错误").to_string();
                self.errors.push(UiError {
                    code,
                    message,
                    timestamp: Local::now().timestamp_millis(),
                });
                self.scroll_to_bottom = true;
            }
            _ => {}
        }
    }
}

impl eframe::App for Agent98App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.deferred_events.is_empty() {
            let evs = std::mem::take(&mut self.deferred_events);
            ctx.input_mut(|i| i.events.extend(evs));
        }

        // Option A: Intercept right-click inside chat viewport at the input source
        // so egui's LabelSelectionState never sees secondary presses (no jump, no clear)
        let mut trigger_chat_menu = false;
        let mut suppress_pointer = false;
        if self.post_menu_ignore_frames > 0 {
            self.post_menu_ignore_frames -= 1;
            suppress_pointer = true;
        } else {
            let (in_chat, sec_any, sec_released) = ctx.input(|i| {
                let pos = i.pointer.interact_pos().or_else(|| i.pointer.hover_pos());
                let in_chat = pos.map(|p| self.chat_rect.contains(p)).unwrap_or(false);
                let sec_any = i.pointer.secondary_pressed()
                    || i.pointer.secondary_down()
                    || i.pointer.secondary_released()
                    || i.pointer.secondary_clicked();
                let sec_released = i.pointer.secondary_released() || i.pointer.secondary_clicked();
                (in_chat, sec_any, sec_released)
            });
            if in_chat && sec_any {
                suppress_pointer = true;
                if sec_released {
                    trigger_chat_menu = true;
                }
            }
        }
        if suppress_pointer {
            ctx.input_mut(|i| {
                i.pointer = Default::default();
                i.events.retain(|e| !matches!(e, egui::Event::PointerButton { .. }));
            });
        } else {
            // Track left-drag selection anchor/head in chat-content coordinates for Win98 white-on-navy text inversion
            let (pri_pressed, pri_down, ptr_pos, esc) = ctx.input(|i| {
                (
                    i.pointer.primary_pressed(),
                    i.pointer.primary_down(),
                    i.pointer.interact_pos(),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            if pri_pressed || esc {
                self.transcript_all_selected = false;
            }
            if esc {
                self.sel_anchor_content = None;
                self.sel_head_content = None;
            } else if pri_pressed {
                if let Some(p) = ptr_pos {
                    if self.chat_rect.contains(p) {
                        let rel = egui::pos2(p.x - self.chat_content_origin.x, p.y - self.chat_content_origin.y);
                        self.sel_anchor_content = Some(rel);
                        self.sel_head_content = Some(rel);
                    } else {
                        self.sel_anchor_content = None;
                        self.sel_head_content = None;
                    }
                }
            } else if pri_down && self.sel_anchor_content.is_some() {
                if let Some(p) = ptr_pos {
                    let rel = egui::pos2(p.x - self.chat_content_origin.x, p.y - self.chat_content_origin.y);
                    self.sel_head_content = Some(rel);
                }
            }
        }

        // Chat area Ctrl+A / Ctrl+C keyboard shortcuts
        let any_modal_open = self.settings_open
            || self.session_mgr_open
            || self.compact_dialog_open
            || self.help_guide_open
            || self.about_open;
        if !any_modal_open
            && !self.composer_has_focus
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::A))
        {
            if !self.messages.is_empty() || !self.streaming_text.is_empty() {
                self.transcript_all_selected = true;
                let mut state = egui::text_selection::LabelSelectionState::load(ctx);
                state.clear_selection();
                state.store(ctx);
            }
        }
        if self.transcript_all_selected && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::C)) {
            let all = self.format_full_transcript();
            if !all.is_empty() {
                ctx.copy_text(all);
            }
        }

        self.poll_core();
        win98::handle_window_resize(ctx);

        // Titlebar displays ONLY the current project path (no "OLD agent" prefix)
        let proj_title = self
            .active_session
            .as_ref()
            .map(|s| s.project.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(self.selected_project.as_str());
        let title = proj_title.to_string();
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));

        // 1. Top Win98 Title Bar + Single Classic Menu Bar + Etched Groove
        egui::TopBottomPanel::top("top_chrome")
            .frame(egui::Frame::NONE.fill(win98::WIN_BG).inner_margin(egui::Margin { left: 3, right: 3, top: 3, bottom: 0 }))
            .show(ctx, |ui| {
                win98::render_main_titlebar(ui, ctx, &title);
                ui.add_space(1.0);
                self.render_menu_bar(ui);
                win98::draw_etched_groove(ui);
            });

        // 2. Bottom Classic Win98 Status Bar
        egui::TopBottomPanel::bottom("status_bar")
            .frame(egui::Frame::NONE.fill(win98::WIN_BG).inner_margin(egui::Margin { left: 4, right: 4, top: 2, bottom: 4 }))
            .show(ctx, |ui| {
                self.render_status_bar(ui);
            });

        // 3. Bottom Composer + Approval Banner
        egui::TopBottomPanel::bottom("composer_panel")
            .frame(egui::Frame::NONE.fill(win98::WIN_BG).inner_margin(egui::Margin::symmetric(6, 4)))
            .show(ctx, |ui| {
                if !self.approvals.is_empty() {
                    self.render_approval_banner(ui);
                    ui.add_space(4.0);
                }
                self.render_composer(ui);
            });

        // 4. Center Sunken Transcript Viewport (1998 classic style)
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(win98::WIN_BG).inner_margin(egui::Margin { left: 6, right: 6, top: 4, bottom: 2 }))
            .show(ctx, |ui| {
                let chat_bg = if self.transcript_all_selected {
                    win98::WIN_NAVY
                } else {
                    win98::chat_bg_color(&self.chat_background)
                };
                let frame_resp = win98::sunken_panel(chat_bg).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    let scroll = ScrollArea::vertical()
                        .drag_to_scroll(false)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true);
                    scroll.show(ui, |ui| {
                        self.chat_content_origin = ui.min_rect().min;
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(6, 4))
                            .show(ui, |ui| {
                                self.render_chat_feed(ui);
                            });
                        if self.scroll_to_bottom {
                            ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                            self.scroll_to_bottom = false;
                        }
                    });
                });
                win98::draw_bevel(ui, frame_resp.response.rect, true);
                self.chat_rect = frame_resp.response.rect;

                // Native Windows right-click context menu on chat transcript
                if trigger_chat_menu {
                    let has_sel = self.transcript_all_selected
                        || egui::text_selection::LabelSelectionState::load(ctx).has_selection();
                    let has_transcript = !self.messages.is_empty() || !self.streaming_text.is_empty();
                    match crate::native_menu::show_readonly_menu(has_sel, has_transcript) {
                        Some(crate::native_menu::ContextMenuAction::Copy) => {
                            if self.transcript_all_selected {
                                let all = self.format_full_transcript();
                                if !all.is_empty() {
                                    ctx.copy_text(all);
                                }
                                self.post_menu_ignore_frames = 1;
                            } else {
                                self.deferred_events.push(egui::Event::Copy);
                                self.post_menu_ignore_frames = 2;
                            }
                            ctx.request_repaint();
                        }
                        Some(crate::native_menu::ContextMenuAction::SelectAll) => {
                            self.transcript_all_selected = true;
                            let mut state = egui::text_selection::LabelSelectionState::load(ctx);
                            state.clear_selection();
                            state.store(ctx);
                            self.post_menu_ignore_frames = 1;
                            ctx.request_repaint();
                        }
                        _ => {
                            self.post_menu_ignore_frames = 1;
                        }
                    }
                }
            });

        // 5. Outer 2px 98.css Window Frame around entire viewport
        egui::Area::new(egui::Id::new("win98_outer_border"))
            .fixed_pos(egui::Pos2::ZERO)
            .interactable(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                win98::draw_window_bevel(ui, ctx.screen_rect());
            });

        // 6. Modal Dialogs
        dialogs::render_dialogs(self, ctx);

        // 7. Self-Screenshot Tour (when launched with --screenshot-dir)
        self.step_screenshot_tour(ctx);

        // 7. Toast Overlay
        if let Some((text, at)) = &self.toast {
            if at.elapsed().as_secs_f32() < 2.6 {
                egui::Area::new(egui::Id::new("toast_area"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-14.0, -34.0))
                    .show(ctx, |ui| {
                        egui::Frame::NONE
                            .fill(win98::WIN_YELLOW)
                            .stroke(Stroke::new(1.0_f32, win98::WIN_BLACK))
                            .inner_margin(egui::Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.label(RichText::new(text).color(win98::WIN_BLACK).size(12.5));
                            });
                    });
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            } else {
                self.toast = None;
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.core.shutdown();
    }
}

impl Agent98App {
    fn render_menu_bar(&mut self, ui: &mut egui::Ui) {
        let mut open_menu = self.open_menu.take();
        let mut action: Option<Box<dyn FnOnce(&mut Agent98App)>> = None;

        win98::Win98Menu::show(ui, &mut open_menu, |ui, bar| {
            bar.menu(ui, "project", "项目(P)", |ui, close| {
                if win98::menu_item(ui, "选择项目文件夹...", true) {
                    *close = true;
                    action = Some(Box::new(|app| app.pick_directory_and_select()));
                }
                if win98::menu_item(ui, "重新定位当前会话项目...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        if let Some(s) = app.active_session.clone() {
                            app.relocate_session(s.id, Some(&s.project));
                        } else {
                            app.session_mgr_open = true;
                        }
                    }));
                }
                win98::menu_separator(ui);
                ui.label(RichText::new("  最近项目").small().color(win98::WIN_MUTED));
                if self.projects.is_empty() {
                    win98::menu_item(ui, "（无最近项目）", false);
                } else {
                    let recents = self.projects.clone();
                    for p in recents.iter().take(10) {
                        let prefix = if p == &self.selected_project { "* " } else { "  " };
                        let p_clone = p.clone();
                        if win98::menu_item(ui, &format!("{prefix}{p}"), true) {
                            *close = true;
                            action = Some(Box::new(move |app| app.select_project(p_clone)));
                        }
                    }
                }
            });

            bar.menu(ui, "session", "会话(S)", |ui, close| {
                if win98::menu_item(ui, "新建会话", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        let proj = app
                            .active_session
                            .as_ref()
                            .map(|s| s.project.clone())
                            .unwrap_or_else(|| app.selected_project.clone());
                        if proj.is_empty() {
                            app.pick_directory_and_select();
                        } else {
                            app.create_session_for_project(proj);
                        }
                    }));
                }
                if win98::menu_item(ui, "历史会话管理...", true) {
                    *close = true;
                    action = Some(Box::new(|app| app.session_mgr_open = true));
                }
                win98::menu_separator(ui);
                if win98::menu_item(ui, "压缩上下文...", true) {
                    *close = true;
                    action = Some(Box::new(|app| app.compact_dialog_open = true));
                }
                if win98::menu_item(ui, "刷新会话快照", self.active_session.is_some()) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        if let Some(s) = &app.active_session {
                            let id = s.id.clone();
                            app.call_core("session.snapshot", json!({ "id": id }), PendingOp::SessionSnapshot);
                            app.show_toast("已刷新会话快照");
                        }
                    }));
                }
            });

            bar.menu(ui, "model", "模型(M)", |ui, close| {
                if self.models.is_empty() {
                    win98::menu_item(ui, "（请先在设置中配置提供商）", false);
                } else {
                    let active_key = self
                        .active_session
                        .as_ref()
                        .map(|s| Self::format_model_key(&s.provider_id, &s.model_id))
                        .unwrap_or_else(|| self.selected_model_key.clone());
                    let models = self.models.clone();
                    for m in models {
                        let key = Self::format_model_key(&m.provider_id, &m.id);
                        let label = format!(
                            "{}{} / {}",
                            if key == active_key { "* " } else { "  " },
                            m.provider_name,
                            m.name.as_deref().unwrap_or(&m.id)
                        );
                        if win98::menu_item(ui, &label, !self.is_busy()) {
                            *close = true;
                            action = Some(Box::new(move |app| app.switch_model(key)));
                        }
                    }
                }
                win98::menu_separator(ui);
                if win98::menu_item(ui, "管理提供商与模型...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        app.settings_open = true;
                        app.settings_tab = SettingsTab::Providers;
                    }));
                }
            });

            bar.menu(ui, "settings", "设置(O)", |ui, close| {
                if win98::menu_item(ui, "提供商与模型...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        app.settings_open = true;
                        app.settings_tab = SettingsTab::Providers;
                    }));
                }
                if win98::menu_item(ui, "网络代理...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        app.settings_open = true;
                        app.settings_tab = SettingsTab::Proxy;
                        app.call_core("proxy.get", json!({}), PendingOp::ProxyGet);
                    }));
                }
                if win98::menu_item(ui, "外观与背景...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        app.settings_open = true;
                        app.settings_tab = SettingsTab::Appearance;
                        app.call_core("ui.get", json!({}), PendingOp::UiGet);
                    }));
                }
                if win98::menu_item(ui, "技能 (Skills)...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        app.settings_open = true;
                        app.settings_tab = SettingsTab::Skills;
                        app.call_core("skills.list", json!({}), PendingOp::SkillsList);
                    }));
                }
                if win98::menu_item(ui, "MCP 服务...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        app.settings_open = true;
                        app.settings_tab = SettingsTab::Mcp;
                        app.call_core("mcp.list", json!({}), PendingOp::McpList);
                    }));
                }
                win98::menu_separator(ui);
                if win98::menu_item(ui, "便携数据与信息...", true) {
                    *close = true;
                    action = Some(Box::new(|app| {
                        app.settings_open = true;
                        app.settings_tab = SettingsTab::Data;
                    }));
                }
            });

            bar.menu(ui, "help", "帮助(H)", |ui, close| {
                if win98::menu_item(ui, "快速使用说明...", true) {
                    *close = true;
                    action = Some(Box::new(|app| app.help_guide_open = true));
                }
                if win98::menu_item(ui, "关于 OLD agent...", true) {
                    *close = true;
                    action = Some(Box::new(|app| app.about_open = true));
                }
            });
        });

        self.open_menu = open_menu;
        if let Some(cb) = action {
            cb(self);
        }
    }

    fn render_chat_feed(&mut self, ui: &mut egui::Ui) {
        if self.messages.is_empty()
            && self.streaming_text.is_empty()
            && self.live_tools.is_empty()
            && self.errors.is_empty()
            && !self.is_busy()
        {
            return;
        }

        // Index toolResult messages by toolCallId
        let mut tool_results: HashMap<String, ChatMessage> = HashMap::new();
        for m in &self.messages {
            if m.role == "toolResult" {
                if let Some(cid) = &m.tool_call_id {
                    tool_results.insert(cid.clone(), m.clone());
                }
            }
        }

        let mut rendered_tool_ids: HashSet<String> = HashSet::new();
        let messages = self.messages.clone();
        let mut has_rendered_turn = false;
        let has_partial = !self.transcript_all_selected
            && egui::text_selection::LabelSelectionState::load(ui.ctx()).has_selection();
        let sel_ctx = ChatSelCtx {
            all_selected: self.transcript_all_selected,
            partial_span: if has_partial {
                match (self.sel_anchor_content, self.sel_head_content) {
                    (Some(a), Some(b)) if (a - b).length_sq() > 4.0 => Some((
                        egui::pos2(self.chat_content_origin.x + a.x, self.chat_content_origin.y + a.y),
                        egui::pos2(self.chat_content_origin.x + b.x, self.chat_content_origin.y + b.y),
                    )),
                    _ => None,
                }
            } else {
                None
            },
        };

        for (idx, msg) in messages.iter().enumerate() {
            if msg.role == "toolResult" {
                if let Some(cid) = &msg.tool_call_id {
                    if rendered_tool_ids.contains(cid) {
                        continue;
                    }
                }
                let orphan = LiveTool {
                    id: msg.tool_call_id.clone().unwrap_or_else(|| format!("orphan-{idx}")),
                    name: msg.tool_name.clone().unwrap_or_else(|| "tool".into()),
                    arguments: Value::Null,
                    status: if msg.is_error.unwrap_or(false) {
                        ToolStatus::Error
                    } else {
                        ToolStatus::Done
                    },
                    result_text: Some(msg.text.clone()),
                };
                self.render_tool_card(ui, &orphan);
                ui.add_space(6.0);
                continue;
            }

            if msg.role == "user" {
                if has_rendered_turn {
                    draw_turn_divider(ui);
                }
                render_message_card(ui, "你", &msg.text, msg.timestamp, true, false, &sel_ctx);
                ui.add_space(4.0);
                has_rendered_turn = true;
                continue;
            }

            if msg.role == "assistant" {
                if !msg.text.trim().is_empty() {
                    if has_rendered_turn {
                        draw_turn_divider(ui);
                    }
                    let speaker = self.model_display_name_for(msg.provider.as_deref(), msg.model.as_deref());
                    render_message_card(ui, &speaker, &msg.text, msg.timestamp, false, false, &sel_ctx);
                    ui.add_space(4.0);
                    has_rendered_turn = true;
                }
                for tc in &msg.tool_calls {
                    rendered_tool_ids.insert(tc.id.clone());
                    let tool = if let Some(live) = self.live_tools.get(&tc.id) {
                        live.clone()
                    } else {
                        let res = tool_results.get(&tc.id);
                        LiveTool {
                            id: tc.id.clone(),
                            name: tc.name.clone(),
                            arguments: tc.arguments.clone(),
                            status: match res {
                                Some(r) if r.is_error.unwrap_or(false) => ToolStatus::Error,
                                _ => ToolStatus::Done,
                            },
                            result_text: res.map(|r| r.text.clone()),
                        }
                    };
                    self.render_tool_card(ui, &tool);
                    ui.add_space(4.0);
                }
            }
        }

        // Live tools not yet persisted
        let live_list: Vec<LiveTool> = self.live_tools.values().cloned().collect();
        for tool in live_list {
            if !rendered_tool_ids.contains(&tool.id) {
                self.render_tool_card(ui, &tool);
                ui.add_space(4.0);
            }
        }

        // Compactions
        for c in &self.compactions {
            egui::Frame::NONE
                .fill(Color32::from_rgb(246, 246, 238))
                .stroke(Stroke::new(1.0, win98::WIN_DARK))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("── 上下文已压缩 ──").strong().color(win98::WIN_NAVY));
                    ui.add_space(4.0);
                    ui.label(&c.summary);
                });
            ui.add_space(6.0);
        }

        // Streaming / Thinking indicator (classic 1998 style, green thinking prompt)
        if !self.streaming_text.is_empty() {
            if has_rendered_turn {
                draw_turn_divider(ui);
            }
            let speaker = self.current_model_display_name();
            let draft = format!("{}_", self.streaming_text);
            render_message_card(ui, &speaker, &draft, None, false, true, &sel_ctx);
            ui.add_space(6.0);
        } else if self.is_busy() {
            let label = match self.run_state.as_str() {
                "compacting" => "* 正在压缩上下文...",
                "stopping" => "* 正在停止...",
                _ => "* 思考中...",
            };
            let thinking_col = if self.transcript_all_selected {
                Color32::from_rgb(144, 238, 144)
            } else {
                win98::WIN_OK
            };
            ui.label(RichText::new(label).size(14.5).color(thinking_col));
            ui.add_space(4.0);
        }

        // Errors
        let mut clear_errors = false;
        let mut open_providers = false;
        let mut new_sess = false;
        let mut relocate = false;

        for err in &self.errors {
            egui::Frame::NONE
                .fill(win98::WIN_ERR_BG)
                .stroke(Stroke::new(1.5, win98::WIN_ERR_BORDER))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!("错误 ({})", err.code))
                            .strong()
                            .color(win98::WIN_ERR_BORDER),
                    );
                    ui.add_space(4.0);
                    ui.label(&err.message);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if matches!(
                            err.code.as_str(),
                            "PROVIDER_MISSING" | "MODEL_ERROR" | "CONNECTION_FAILED"
                        ) && win98::small_button(ui, "打开提供商设置").clicked()
                        {
                            open_providers = true;
                        }
                        if err.code == "SESSION_DATA_MISSING" && win98::small_button(ui, "新建会话").clicked() {
                            new_sess = true;
                        }
                        if (err.message.contains("项目目录") || err.message.contains("ENOENT"))
                            && win98::small_button(ui, "重新定位项目").clicked()
                        {
                            relocate = true;
                        }
                        if win98::small_button(ui, "忽略提示").clicked() {
                            clear_errors = true;
                        }
                    });
                });
            ui.add_space(6.0);
        }

        if clear_errors {
            self.errors.clear();
        }
        if open_providers {
            self.settings_open = true;
            self.settings_tab = SettingsTab::Providers;
        }
        if new_sess {
            let proj = self.selected_project.clone();
            if !proj.is_empty() {
                self.create_session_for_project(proj);
            }
        }
        if relocate {
            if let Some(s) = self.active_session.clone() {
                self.relocate_session(s.id, Some(&s.project));
            }
        }
    }

    fn render_tool_card(&mut self, ui: &mut egui::Ui, tool: &LiveTool) {
        let is_err = tool.status == ToolStatus::Error;
        let fill = if is_err { win98::WIN_ERR_BG } else { win98::WIN_TOOL_BG };
        let border = if is_err { win98::WIN_ERR_BORDER } else { win98::WIN_DARK };
        let expanded = self.expanded_tools.contains(&tool.id);

        egui::Frame::NONE
            .fill(fill)
            .stroke(Stroke::new(1.0, border))
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (status_txt, status_col) = match tool.status {
                        ToolStatus::Running => ("执行中...", Color32::from_rgb(160, 100, 0)),
                        ToolStatus::Done => ("完成", win98::WIN_OK),
                        ToolStatus::Error => ("失败", win98::WIN_ERR_BORDER),
                    };
                    ui.label(RichText::new(format!("[{}]", tool.name)).monospace().strong());
                    ui.label(RichText::new(summarize_args(&tool.arguments)).monospace().small().color(win98::WIN_MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let toggle_txt = if expanded { "收起 [-]" } else { "详情 [+]" };
                        if ui.small_button(toggle_txt).clicked() {
                            if expanded {
                                self.expanded_tools.remove(&tool.id);
                            } else {
                                self.expanded_tools.insert(tool.id.clone());
                            }
                        }
                        ui.label(RichText::new(status_txt).small().color(status_col));
                    });
                });

                if expanded {
                    ui.separator();
                    ui.label(RichText::new("参数：").small().strong().color(win98::WIN_NAVY));
                    let args_str = serde_json::to_string_pretty(&tool.arguments).unwrap_or_default();
                    ScrollArea::vertical().id_salt(format!("targs-{}", tool.id)).max_height(120.0).show(ui, |ui| {
                        ui.label(RichText::new(args_str).monospace().small());
                    });
                    if let Some(res) = &tool.result_text {
                        ui.add_space(4.0);
                        ui.label(RichText::new("结果：").small().strong().color(win98::WIN_NAVY));
                        ScrollArea::vertical().id_salt(format!("tres-{}", tool.id)).max_height(180.0).show(ui, |ui| {
                            ui.label(RichText::new(res).monospace().small());
                        });
                    }
                }
            });
    }

    fn render_approval_banner(&mut self, ui: &mut egui::Ui) {
        let Some(current) = self.approvals.first().cloned() else {
            return;
        };
        let remaining = self.approvals.len().saturating_sub(1);

        egui::Frame::NONE
            .fill(win98::WIN_WARN_BG)
            .stroke(Stroke::new(2.0, win98::WIN_WARN_BORDER))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("! 操作确认：{} — {}", current.tool, friendly_tool_action(&current.tool)))
                            .strong()
                            .color(Color32::from_rgb(102, 60, 0)),
                    );
                    if remaining > 0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("还有 {remaining} 项待确认")).small().color(win98::WIN_MUTED));
                        });
                    }
                });
                ui.add_space(4.0);
                let args_pretty = serde_json::to_string_pretty(&current.arguments).unwrap_or_default();
                win98::sunken_panel(win98::WIN_WHITE).show(ui, |ui| {
                    ScrollArea::vertical().max_height(90.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(args_pretty).monospace().small());
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if win98::primary_button(ui, "允许 (仅本次)").clicked() {
                        let id = current.id.clone();
                        self.call_core(
                            "approval.respond",
                            json!({ "id": id, "allowed": true }),
                            PendingOp::ApprovalRespond(id),
                        );
                    }
                    if win98::button(ui, "✕ 拒绝").clicked() {
                        let id = current.id.clone();
                        self.call_core(
                            "approval.respond",
                            json!({ "id": id, "allowed": false }),
                            PendingOp::ApprovalRespond(id),
                        );
                    }
                });
            });
    }

    fn render_composer(&mut self, ui: &mut egui::Ui) {
        let mut trigger_send = false;
        ui.horizontal(|ui| {
            // Account for sunken_panel inner margin (10px) + item spacing (6px) + button(s) + right inset
            let btn_area = if self.is_busy() { 166.0 } else { 96.0 };
            let input_width = (ui.available_width() - btn_area).max(200.0);
            let frame_resp = win98::sunken_panel(win98::WIN_WHITE).show(ui, |ui| {
                let te = TextEdit::multiline(&mut self.composer_text)
                    .desired_width(input_width)
                    .desired_rows(2)
                    .frame(false)
                    .hint_text("输入消息... (Enter 发送，Shift+Enter 换行)");
                let te_out = te.show(ui);
                // Invert selected / IME preedit text to crisp #FFFFFF on #000080 Win98 navy
                if let Some(range) = te_out.cursor_range {
                    if !range.is_empty() && !self.composer_text.is_empty() {
                        let [min_c, max_c] = range.sorted_cursors();
                        let white_job = invert_job_to_white((*te_out.galley.job).clone());
                        let white_galley = ui.painter().layout_job(white_job);
                        let gpos = te_out.galley_pos;
                        let box_rect = te_out.response.rect;
                        for ri in min_c.rcursor.row..=max_c.rcursor.row.min(white_galley.rows.len().saturating_sub(1)) {
                            let row = &white_galley.rows[ri];
                            let left = if ri == min_c.rcursor.row {
                                row.x_offset(min_c.rcursor.column)
                            } else {
                                row.rect.left()
                            };
                            let right = if ri == max_c.rcursor.row {
                                row.x_offset(max_c.rcursor.column)
                            } else {
                                row.rect.right()
                            };
                            if right > left + 0.5 {
                                let clip = egui::Rect::from_min_max(
                                    egui::pos2(gpos.x + left, gpos.y + row.min_y()),
                                    egui::pos2(gpos.x + right, gpos.y + row.max_y()),
                                )
                                .intersect(box_rect);
                                if clip.width() > 0.5 && clip.height() > 0.5 {
                                    ui.painter().rect_filled(clip, egui::CornerRadius::ZERO, win98::WIN_NAVY);
                                    ui.painter()
                                        .with_clip_rect(clip)
                                        .galley(gpos, white_galley.clone(), win98::WIN_WHITE);
                                }
                            }
                        }
                    }
                }
                let resp = te_out.response;
                self.composer_has_focus = resp.has_focus();
                if resp.secondary_clicked() {
                    resp.request_focus();
                    let clip = crate::native_menu::read_clipboard_text();
                    let has_sel = egui::TextEdit::load_state(ui.ctx(), resp.id)
                        .and_then(|s| s.cursor.char_range())
                        .map(|r| r.primary != r.secondary)
                        .unwrap_or(false);
                    if let Some(act) = crate::native_menu::show_editable_menu(has_sel, clip.is_some()) {
                        match act {
                            crate::native_menu::ContextMenuAction::Cut => {
                                self.deferred_events.push(egui::Event::Cut);
                            }
                            crate::native_menu::ContextMenuAction::Copy => {
                                self.deferred_events.push(egui::Event::Copy);
                            }
                            crate::native_menu::ContextMenuAction::Paste => {
                                if let Some(txt) = clip {
                                    self.deferred_events.push(egui::Event::Paste(txt));
                                }
                            }
                            crate::native_menu::ContextMenuAction::SelectAll => {
                                self.deferred_events.push(egui::Event::Key {
                                    key: egui::Key::A,
                                    physical_key: Some(egui::Key::A),
                                    pressed: true,
                                    repeat: false,
                                    modifiers: egui::Modifiers::CTRL,
                                });
                            }
                        }
                        self.post_menu_ignore_frames = 1;
                        ui.ctx().request_repaint();
                    }
                }
                if resp.has_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                {
                    if self.composer_text.ends_with('\n') {
                        self.composer_text.pop();
                    }
                    trigger_send = true;
                }
            });
            win98::draw_bevel(ui, frame_resp.response.rect, true);

            if win98::sized_button(ui, !self.is_busy(), "发送", Vec2::new(74.0, 36.0), true).clicked() {
                trigger_send = true;
            }
            if self.is_busy() {
                if win98::sized_button(
                    ui,
                    self.run_state != "stopping",
                    "停止",
                    Vec2::new(64.0, 36.0),
                    false,
                )
                .clicked()
                {
                    self.stop_run();
                }
            }
        });

        if trigger_send {
            self.send_message();
        }
    }

    fn render_status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (st_label, led_col) = match self.run_state.as_str() {
                "starting" => ("启动中...", Color32::from_rgb(230, 150, 0)),
                "running" => ("执行中...", Color32::from_rgb(230, 150, 0)),
                "compacting" => ("压缩中...", Color32::from_rgb(230, 150, 0)),
                "stopping" => ("停止中...", Color32::from_rgb(230, 150, 0)),
                "completed" => ("已完成", win98::WIN_OK),
                "stopped" => ("已停止", win98::WIN_DARK),
                "failed" => ("出错", win98::WIN_ERR_BORDER),
                _ => ("就绪", win98::WIN_OK),
            };
            win98::status_pane(ui, |ui| {
                win98::paint_status_led(ui, led_col);
                ui.label(RichText::new(st_label).small());
            });

            let project = self
                .active_session
                .as_ref()
                .map(|s| s.project.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(self.selected_project.as_str());
            let proj_txt = if project.is_empty() {
                "项目: 未选择".to_string()
            } else {
                format!("项目: {}", truncate_middle(project, 40))
            };
            if win98::status_pane(ui, |ui| {
                ui.label(RichText::new(proj_txt).small());
            })
            .interact(Sense::click())
            .on_hover_text(if project.is_empty() { "点击选择项目" } else { project })
            .clicked()
            {
                self.session_mgr_open = true;
            }

            let model_txt = if let Some(s) = &self.active_session {
                format!("模型: {}", s.model_id)
            } else if let Some((_, m)) = Self::parse_model_key(&self.selected_model_key) {
                format!("模型: {m}")
            } else {
                "模型: 未配置".to_string()
            };
            if win98::status_pane(ui, |ui| {
                ui.label(RichText::new(model_txt).small());
            })
            .interact(Sense::click())
            .on_hover_text("点击管理提供商与模型")
            .clicked()
            {
                self.settings_open = true;
                self.settings_tab = SettingsTab::Providers;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                win98::draw_resize_grip(ui);
                let usage_txt = match &self.usage_totals {
                    Some(u) if u.cache_read > 0 => {
                        format!("Token: 入 {} · 出 {} · 缓 {}", u.input, u.output, u.cache_read)
                    }
                    Some(u) => format!("Token: 入 {} · 出 {}", u.input, u.output),
                    None => "Token: 不可用".to_string(),
                };
                win98::status_pane(ui, |ui| {
                    ui.label(RichText::new(usage_txt).small());
                })
                .on_hover_text("Pi 归一化统计，不代表账单费用；上游未返回用量时可能显示 0");
            });
        });
    }
}

struct ChatSelCtx {
    all_selected: bool,
    partial_span: Option<(egui::Pos2, egui::Pos2)>,
}

fn invert_job_to_white(mut job: egui::text::LayoutJob) -> egui::text::LayoutJob {
    for sec in &mut job.sections {
        sec.format.color = win98::WIN_WHITE;
        if sec.format.underline.width > 0.0 {
            sec.format.underline.color = win98::WIN_WHITE;
        }
        if sec.format.strikethrough.width > 0.0 {
            sec.format.strikethrough.color = win98::WIN_WHITE;
        }
    }
    job
}

/// Renders a chat label with authentic Win98 #000080 deep-blue selection + #FFFFFF inverted text
fn chat_label(ui: &mut egui::Ui, job: egui::text::LayoutJob, sel_ctx: &ChatSelCtx) -> egui::Response {
    if sel_ctx.all_selected {
        return ui.label(invert_job_to_white(job));
    }
    let job_for_overlay = if sel_ctx.partial_span.is_some() {
        Some(job.clone())
    } else {
        None
    };
    let resp = ui.label(job);

    if let (Some((a, b)), Some(raw_job)) = (sel_ctx.partial_span, job_for_overlay) {
        let (top_pt, bot_pt) = if a.y < b.y || ((a.y - b.y).abs() < 1.0 && a.x <= b.x) {
            (a, b)
        } else {
            (b, a)
        };
        let r = resp.rect;
        // Check if vertical drag span overlaps this label
        if bot_pt.y >= r.min.y && top_pt.y <= r.max.y {
            let mut white_job = invert_job_to_white(raw_job);
            white_job.wrap.max_width = r.width().max(1.0);
            let white_galley = ui.painter().layout_job(white_job);

            let local_start = if top_pt.y < r.min.y {
                egui::vec2(0.0, 0.0)
            } else {
                egui::vec2((top_pt.x - r.min.x).max(0.0), (top_pt.y - r.min.y).clamp(0.0, r.height()))
            };
            let local_end = if bot_pt.y > r.max.y {
                egui::vec2(r.width() + 4.0, r.height())
            } else {
                egui::vec2((bot_pt.x - r.min.x).max(0.0), (bot_pt.y - r.min.y).clamp(0.0, r.height()))
            };

            let c_start = white_galley.cursor_from_pos(local_start);
            let c_end = white_galley.cursor_from_pos(local_end);
            let (min_c, max_c) = if c_start.ccursor.index <= c_end.ccursor.index {
                (c_start.rcursor, c_end.rcursor)
            } else {
                (c_end.rcursor, c_start.rcursor)
            };

            if min_c != max_c {
                for ri in min_c.row..=max_c.row.min(white_galley.rows.len().saturating_sub(1)) {
                    let row = &white_galley.rows[ri];
                    let left = if ri == min_c.row { row.x_offset(min_c.column) } else { row.rect.left() };
                    let right = if ri == max_c.row { row.x_offset(max_c.column) } else { row.rect.right() };
                    if right > left + 0.5 {
                        let clip = egui::Rect::from_min_max(
                            egui::pos2(r.min.x + left, r.min.y + row.min_y()),
                            egui::pos2(r.min.x + right, r.min.y + row.max_y()),
                        );
                        ui.painter().rect_filled(clip, egui::CornerRadius::ZERO, win98::WIN_NAVY);
                        ui.painter()
                            .with_clip_rect(clip)
                            .galley(r.min, white_galley.clone(), win98::WIN_WHITE);
                    }
                }
            }
        }
    }
    resp
}

fn draw_turn_divider(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

fn render_message_card(
    ui: &mut egui::Ui,
    role_label: &str,
    text: &str,
    timestamp: Option<i64>,
    is_user: bool,
    _streaming: bool,
    sel_ctx: &ChatSelCtx,
) {
    // Authentic 1998 clean plain transcript style
    let prefix_color = if sel_ctx.all_selected {
        win98::WIN_WHITE
    } else if is_user {
        win98::WIN_BLACK
    } else {
        win98::WIN_NAVY
    };
    let time_color = if sel_ctx.all_selected {
        win98::WIN_LIGHT
    } else {
        win98::WIN_MUTED
    };
    let time_str = timestamp.map(format_clock).unwrap_or_default();

    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{role_label}:")).size(15.5).color(prefix_color));
        if !time_str.is_empty() {
            ui.label(RichText::new(format!("[{time_str}]")).small().color(time_color));
        }
    });
    egui::Frame::NONE
        .inner_margin(egui::Margin { left: 16, right: 4, top: 2, bottom: 2 })
        .show(ui, |ui| {
            render_formatted_body(ui, text, sel_ctx);
        });
}

/// Renders Markdown (headings, lists, blockquotes, tables, hr, bold, italic, code, links) + LaTeX symbols
fn render_formatted_body(ui: &mut egui::Ui, text: &str, sel_ctx: &ChatSelCtx) {
    let mut in_code = false;
    let mut lang = String::new();
    let mut buf = String::new();

    let flush_text = |ui: &mut egui::Ui, s: &str| {
        let lines: Vec<&str> = s.trim_end().lines().collect();
        let mut idx = 0;
        while idx < lines.len() {
            let raw_line = lines[idx];
            let trimmed = raw_line.trim();

            if trimmed.is_empty() {
                ui.add_space(4.0);
                idx += 1;
                continue;
            }

            // Horizontal rule: --- / *** / ___ (use blank spacing so dividers stay exclusive to user/AI turns)
            if trimmed.len() >= 3
                && (trimmed.chars().all(|c| c == '-' || c == ' ') && trimmed.matches('-').count() >= 3
                    || trimmed.chars().all(|c| c == '*' || c == ' ') && trimmed.matches('*').count() >= 3
                    || trimmed.chars().all(|c| c == '_' || c == ' ') && trimmed.matches('_').count() >= 3)
            {
                ui.add_space(6.0);
                idx += 1;
                continue;
            }

            // Markdown table: | a | b | followed by | --- | --- |
            if trimmed.starts_with('|') && trimmed.ends_with('|') && idx + 1 < lines.len() {
                let next_trim = lines[idx + 1].trim();
                if next_trim.starts_with('|') && next_trim.contains("---") {
                    let mut table_rows: Vec<Vec<String>> = Vec::new();
                    table_rows.push(parse_md_table_row(trimmed));
                    idx += 2; // skip header + separator
                    while idx < lines.len() {
                        let r_trim = lines[idx].trim();
                        if r_trim.starts_with('|') && r_trim.ends_with('|') {
                            table_rows.push(parse_md_table_row(r_trim));
                            idx += 1;
                        } else {
                            break;
                        }
                    }
                    render_md_table(ui, &table_rows, idx, sel_ctx);
                    ui.add_space(4.0);
                    continue;
                }
            }

            // Headings # .. ######
            if let Some((level, content)) = parse_heading_line(raw_line) {
                let size = match level {
                    1 => 17.5,
                    2 => 16.0,
                    3 => 15.0,
                    _ => 14.5,
                };
                ui.add_space(2.0);
                chat_label(ui, build_inline_markdown_job(content, size, true), sel_ctx);
                ui.add_space(2.0);
                idx += 1;
                continue;
            }

            // Blockquote > ... (clean underline, no │ or divider)
            if let Some(rest) = trimmed.strip_prefix("> ").or_else(|| trimmed.strip_prefix('>')) {
                let content = rest.trim_start();
                if !content.is_empty() {
                    let mut job = build_inline_markdown_job(content, 13.5, false);
                    let quote_stroke = Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120));
                    for sec in &mut job.sections {
                        sec.format.underline = quote_stroke;
                        if sec.format.color == win98::WIN_BLACK {
                            sec.format.color = Color32::from_rgb(70, 70, 70);
                        }
                    }
                    chat_label(ui, job, sel_ctx);
                }
                idx += 1;
                continue;
            }

            // Bullet list: - / * / + (SimSun-safe ASCII/GBK bullets, zero missing-glyph squares)
            let indent_spaces = raw_line.len() - raw_line.trim_start().len();
            let trimmed_start = raw_line.trim_start();
            if let Some(rest) = trimmed_start
                .strip_prefix("- ")
                .or_else(|| trimmed_start.strip_prefix("* "))
                .or_else(|| trimmed_start.strip_prefix("+ "))
            {
                let bullet = if indent_spaces >= 2 { "    - " } else { "  · " };
                let decorated = format!("{bullet}{rest}");
                chat_label(ui, build_inline_markdown_job(&decorated, 14.0, false), sel_ctx);
                idx += 1;
                continue;
            }

            // Ordered list: 1. ...
            if let Some((num_prefix, rest)) = parse_ordered_list_line(trimmed_start) {
                let pad = if indent_spaces >= 2 { "    " } else { "  " };
                let decorated = format!("{pad}{num_prefix} {rest}");
                chat_label(ui, build_inline_markdown_job(&decorated, 14.0, false), sel_ctx);
                idx += 1;
                continue;
            }

            // Normal paragraph line
            chat_label(ui, build_inline_markdown_job(raw_line, 14.0, false), sel_ctx);
            idx += 1;
        }
    };

    let flush_code = |ui: &mut egui::Ui, lang: &str, code: &str| {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let lang_col = if sel_ctx.all_selected { win98::WIN_LIGHT } else { win98::WIN_MUTED };
            ui.label(
                RichText::new(format!("[{}]", if lang.is_empty() { "code" } else { lang }))
                    .monospace()
                    .small()
                    .color(lang_col),
            );
            if win98::small_button(ui, "复制").clicked() {
                ui.ctx().copy_text(code.to_string());
            }
        });
        egui::Frame::NONE
            .inner_margin(egui::Margin { left: 10, right: 4, top: 2, bottom: 2 })
            .show(ui, |ui| {
                ScrollArea::horizontal().drag_to_scroll(false).id_salt(code.len()).show(ui, |ui| {
                    let mut job = egui::text::LayoutJob::default();
                    job.append(
                        code,
                        0.0,
                        egui::text::TextFormat {
                            font_id: egui::FontId::monospace(12.5),
                            color: Color32::from_rgb(24, 24, 24),
                            ..Default::default()
                        },
                    );
                    chat_label(ui, job, sel_ctx);
                });
            });
        ui.add_space(4.0);
    };

    for line in text.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("```") {
            if !in_code {
                flush_text(ui, &buf);
                buf.clear();
                in_code = true;
                lang = rest.trim().to_string();
            } else {
                flush_code(ui, &lang, &buf);
                buf.clear();
                lang.clear();
                in_code = false;
            }
        } else {
            if !buf.is_empty() {
                buf.push('\n');
            }
            buf.push_str(line);
        }
    }

    if in_code {
        flush_code(ui, &lang, &buf);
    } else {
        flush_text(ui, &buf);
    }
}

fn parse_heading_line(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes) == Some(&b' ') {
        Some((hashes, trimmed[hashes + 1..].trim_start()))
    } else {
        None
    }
}

fn parse_ordered_list_line(trimmed: &str) -> Option<(&str, &str)> {
    let digits = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && trimmed.as_bytes().get(digits) == Some(&b'.') && trimmed.as_bytes().get(digits + 1) == Some(&b' ') {
        Some((&trimmed[..=digits], trimmed[digits + 2..].trim_start()))
    } else {
        None
    }
}

fn parse_md_table_row(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|c| c.trim().to_string()).collect()
}

fn render_md_table(ui: &mut egui::Ui, rows: &[Vec<String>], salt: usize, sel_ctx: &ChatSelCtx) {
    if rows.is_empty() {
        return;
    }
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    ui.add_space(3.0);
    egui::Grid::new(("md_table", salt, rows.len()))
        .num_columns(cols)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            for (r_idx, row) in rows.iter().enumerate() {
                for c_idx in 0..cols {
                    let cell = row.get(c_idx).map(|s| s.as_str()).unwrap_or("");
                    chat_label(ui, build_inline_markdown_job(cell, 13.5, r_idx == 0), sel_ctx);
                }
                ui.end_row();
            }
        });
    ui.add_space(3.0);
}

fn convert_latex_symbols(input: &str) -> String {
    let mut s = input.to_string();
    // Strip common math delimiters around expressions
    for delim in ["$$", "\\(", "\\)", "\\[", "\\]"] {
        s = s.replace(delim, "");
    }
    // Strip inline $...$ when it doesn't look like a currency amount (e.g. $100)
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '$' {
            if let Some(rel_end) = chars[i + 1..].iter().position(|&c| c == '$') {
                let inner: String = chars[i + 1..i + 1 + rel_end].iter().collect();
                let is_currency = inner.trim().chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
                    && !inner.contains('\\')
                    && !inner.contains('^')
                    && !inner.contains('_');
                if !is_currency && !inner.is_empty() {
                    out.push_str(&render_latex_expr(&inner));
                    i = i + 1 + rel_end + 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    render_latex_expr(&out)
}

fn to_simsun_superscript(s: &str) -> Option<&'static str> {
    match s {
        "1" => Some("¹"),
        "2" => Some("²"),
        "3" => Some("³"),
        _ => None,
    }
}

fn read_script_arg(chars: &[char], start: usize) -> Option<(String, usize)> {
    if let Some((inner, after)) = read_brace_group(chars, start) {
        return Some((render_latex_expr(&inner).trim().to_string(), after));
    }
    let mut i = start;
    while i < chars.len() && chars[i] == ' ' {
        i += 1;
    }
    if i < chars.len() {
        Some((chars[i].to_string(), i + 1))
    } else {
        None
    }
}

fn read_brace_group(chars: &[char], start: usize) -> Option<(String, usize)> {
    let mut i = start;
    while i < chars.len() && chars[i] == ' ' {
        i += 1;
    }
    if i >= chars.len() || chars[i] != '{' {
        return None;
    }
    let mut depth = 0usize;
    let content_start = i + 1;
    while i < chars.len() {
        if chars[i] == '{' {
            depth += 1;
        } else if chars[i] == '}' {
            depth -= 1;
            if depth == 0 {
                let inner: String = chars[content_start..i].iter().collect();
                return Some((inner, i + 1));
            }
        }
        i += 1;
    }
    None
}

fn lookup_latex_cmd(cmd: &str) -> Option<&'static str> {
    match cmd {
        "leftrightarrow" => Some("↔"),
        "Leftrightarrow" => Some("<=>"),
        "rightarrow" | "to" => Some("→"),
        "Rightarrow" => Some("=>"),
        "leftarrow" => Some("←"),
        "Leftarrow" => Some("<="),
        "uparrow" => Some("↑"),
        "downarrow" => Some("↓"),
        "approx" => Some("≈"),
        "neq" | "ne" => Some("≠"),
        "leq" | "le" => Some("≤"),
        "geq" | "ge" => Some("≥"),
        "times" => Some("×"),
        "div" => Some("÷"),
        "pm" => Some("±"),
        "mp" => Some("-/+"),
        "cdot" => Some("·"),
        "infty" => Some("∞"),
        "sum" => Some("∑"),
        "prod" => Some("∏"),
        "int" => Some("∫"),
        "iint" => Some("∫∫"),
        "iiint" => Some("∫∫∫"),
        "oint" => Some("∮"),
        "lim" => Some("lim"),
        "sin" => Some("sin"),
        "cos" => Some("cos"),
        "tan" => Some("tan"),
        "log" => Some("log"),
        "ln" => Some("ln"),
        "exp" => Some("exp"),
        "max" => Some("max"),
        "min" => Some("min"),
        "partial" => Some("∂"),
        "nabla" => Some("∇"),
        "forall" => Some("∀"),
        "exists" => Some("∃"),
        "in" => Some("∈"),
        "notin" => Some("!∈"),
        "subset" => Some("⊂"),
        "subseteq" => Some("⊆"),
        "cup" => Some("∪"),
        "cap" => Some("∩"),
        "emptyset" => Some("Ø"),
        "alpha" => Some("α"),
        "beta" => Some("β"),
        "gamma" => Some("γ"),
        "delta" => Some("δ"),
        "epsilon" | "varepsilon" => Some("ε"),
        "theta" => Some("θ"),
        "lambda" => Some("λ"),
        "mu" => Some("μ"),
        "pi" => Some("π"),
        "sigma" => Some("σ"),
        "phi" | "varphi" => Some("φ"),
        "omega" => Some("ω"),
        "Delta" => Some("Δ"),
        "Sigma" => Some("Σ"),
        "Omega" => Some("Ω"),
        "checkmark" => Some("√"),
        "bullet" => Some("·"),
        "dots" | "ldots" | "cdots" => Some("…"),
        "quad" | "qquad" => Some(" "),
        "left" | "right" | "displaystyle" | "limits" | "nolimits" | "big" | "Big" | "bigg" | "Bigg" => Some(""),
        _ => None,
    }
}

/// Word-boundary & brace-aware LaTeX renderer (100% SimSun-safe, zero missing-glyph tofu squares)
fn render_latex_expr(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() {
            let next = chars[i + 1];
            // Spacing commands: \, \: \; \! \ 
            if matches!(next, ',' | ':' | ';' | '!' | ' ') {
                if next != '!' {
                    out.push(' ');
                }
                i += 2;
                continue;
            }
            if matches!(next, '{' | '}' | '%' | '$' | '&' | '#' | '|') {
                out.push(next);
                i += 2;
                continue;
            }
            if next.is_ascii_alphabetic() {
                let cmd_start = i + 1;
                let mut cmd_end = cmd_start;
                while cmd_end < chars.len() && chars[cmd_end].is_ascii_alphabetic() {
                    cmd_end += 1;
                }
                let cmd: String = chars[cmd_start..cmd_end].iter().collect();

                if cmd == "frac" || cmd == "dfrac" || cmd == "tfrac" {
                    if let Some((num_raw, after_num)) = read_brace_group(&chars, cmd_end) {
                        if let Some((den_raw, after_den)) = read_brace_group(&chars, after_num) {
                            let num = render_latex_expr(&num_raw).trim().to_string();
                            let den = render_latex_expr(&den_raw).trim().to_string();
                            let num_s = if num.contains('+') || num.contains('-') || num.contains(' ') {
                                format!("({num})")
                            } else {
                                num
                            };
                            let den_s = if den.contains('+') || den.contains('-') || den.contains(' ') {
                                format!("({den})")
                            } else {
                                den
                            };
                            out.push_str(&format!("{num_s}/{den_s}"));
                            i = after_den;
                            continue;
                        }
                    }
                } else if cmd == "sqrt" {
                    if let Some((inner_raw, after)) = read_brace_group(&chars, cmd_end) {
                        let inner = render_latex_expr(&inner_raw).trim().to_string();
                        if inner.chars().count() == 1 {
                            out.push_str(&format!("√{inner}"));
                        } else {
                            out.push_str(&format!("√({inner})"));
                        }
                        i = after;
                        continue;
                    } else {
                        out.push('√');
                        i = cmd_end;
                        continue;
                    }
                } else if matches!(cmd.as_str(), "text" | "mathrm" | "mathbf" | "mathit" | "operatorname") {
                    if let Some((inner_raw, after)) = read_brace_group(&chars, cmd_end) {
                        out.push_str(&render_latex_expr(&inner_raw));
                        i = after;
                        continue;
                    }
                } else if let Some(sym) = lookup_latex_cmd(&cmd) {
                    out.push_str(sym);
                    i = cmd_end;
                    continue;
                }
            }
        }

        // Combined lower+upper limits after integral / sum / prod / evaluation bar: _{a}^{b} or ^{b}_{a} -> [a→b]
        if (ch == '_' || ch == '^') && i + 1 < chars.len() {
            let prev_is_limit_op = out
                .trim_end()
                .chars()
                .last()
                .map(|p| matches!(p, '∫' | '∮' | '∑' | '∏' | '|'))
                .unwrap_or(false);
            if prev_is_limit_op {
                if let Some((first, after_first)) = read_script_arg(&chars, i + 1) {
                    let mut j = after_first;
                    while j < chars.len() && chars[j] == ' ' {
                        j += 1;
                    }
                    let other_marker = if ch == '_' { '^' } else { '_' };
                    if j < chars.len() && chars[j] == other_marker {
                        if let Some((second, after_second)) = read_script_arg(&chars, j + 1) {
                            let (low, high) = if ch == '_' { (first, second) } else { (second, first) };
                            out.push_str(&format!("[{low}→{high}]"));
                            i = after_second;
                            continue;
                        }
                    }
                }
            }
        }

        // Superscript ^{...} or ^x (use only SimSun-native ¹²³, clean ^ otherwise)
        if ch == '^' && i + 1 < chars.len() {
            if let Some((inner_raw, after)) = read_brace_group(&chars, i + 1) {
                let inner = render_latex_expr(&inner_raw).trim().to_string();
                if let Some(sup) = to_simsun_superscript(&inner) {
                    out.push_str(sup);
                } else if inner.chars().count() == 1 {
                    out.push('^');
                    out.push_str(&inner);
                } else {
                    out.push_str(&format!("^({inner})"));
                }
                i = after;
                continue;
            } else {
                let single = chars[i + 1].to_string();
                if let Some(sup) = to_simsun_superscript(&single) {
                    out.push_str(sup);
                    i += 2;
                    continue;
                }
            }
        }

        // Subscript _{...} (clean _x or _(expr), zero missing-glyph Unicode subscripts)
        if ch == '_' && i + 1 < chars.len() {
            if let Some((inner_raw, after)) = read_brace_group(&chars, i + 1) {
                let inner = render_latex_expr(&inner_raw).trim().to_string();
                if inner.chars().count() == 1 {
                    out.push('_');
                    out.push_str(&inner);
                } else {
                    out.push_str(&format!("_({inner})"));
                }
                i = after;
                continue;
            }
        }

        out.push(ch);
        i += 1;
    }

    // Collapse accidental double spaces created by stripped commands
    while out.contains("  ") && !input.contains("  ") {
        out = out.replace("  ", " ");
    }
    out
}

fn build_inline_markdown_job(raw_line: &str, base_size: f32, is_heading: bool) -> egui::text::LayoutJob {
    use egui::text::{LayoutJob, TextFormat};
    let line = convert_latex_symbols(raw_line);
    let mut job = LayoutJob::default();
    let normal_fmt = TextFormat {
        font_id: egui::FontId::proportional(base_size),
        color: if is_heading { win98::WIN_NAVY } else { win98::WIN_BLACK },
        ..Default::default()
    };
    let bold_fmt = TextFormat {
        font_id: egui::FontId::proportional(base_size),
        color: win98::WIN_NAVY,
        ..Default::default()
    };
    let italic_fmt = TextFormat {
        font_id: egui::FontId::proportional(base_size),
        color: Color32::from_rgb(45, 45, 45),
        italics: true,
        ..Default::default()
    };
    let strike_fmt = TextFormat {
        font_id: egui::FontId::proportional(base_size),
        color: win98::WIN_MUTED,
        strikethrough: Stroke::new(1.0_f32, win98::WIN_MUTED),
        ..Default::default()
    };
    let link_fmt = TextFormat {
        font_id: egui::FontId::proportional(base_size),
        color: Color32::from_rgb(0, 0, 200),
        underline: Stroke::new(1.0_f32, Color32::from_rgb(0, 0, 200)),
        ..Default::default()
    };
    let code_fmt = TextFormat {
        font_id: egui::FontId::monospace((base_size - 1.0).max(12.0)),
        color: Color32::from_rgb(0, 88, 128),
        underline: Stroke::new(1.0_f32, Color32::from_rgb(0, 112, 160)),
        ..Default::default()
    };

    let bytes = line.as_bytes();
    let mut i = 0;
    let mut cur = String::new();
    let flush = |job: &mut LayoutJob, buf: &mut String, fmt: &TextFormat| {
        if !buf.is_empty() {
            job.append(buf, 0.0, fmt.clone());
            buf.clear();
        }
    };

    while i < bytes.len() {
        // Inline code `...`
        if bytes[i] == b'`' {
            if let Some(rel_end) = line[i + 1..].find('`') {
                flush(&mut job, &mut cur, &normal_fmt);
                let inner = &line[i + 1..i + 1 + rel_end];
                job.append(inner, 0.0, code_fmt.clone());
                i = i + 1 + rel_end + 1;
                continue;
            }
        }
        // Bold **...** or __...__
        if (bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'*')
            || (bytes[i] == b'_' && i + 1 < bytes.len() && bytes[i + 1] == b'_')
        {
            let marker = &line[i..i + 2];
            if let Some(rel_end) = line[i + 2..].find(marker) {
                flush(&mut job, &mut cur, &normal_fmt);
                let inner = &line[i + 2..i + 2 + rel_end];
                job.append(inner, 0.0, bold_fmt.clone());
                i = i + 2 + rel_end + 2;
                continue;
            }
        }
        // Strikethrough ~~...~~
        if bytes[i] == b'~' && i + 1 < bytes.len() && bytes[i + 1] == b'~' {
            if let Some(rel_end) = line[i + 2..].find("~~") {
                flush(&mut job, &mut cur, &normal_fmt);
                let inner = &line[i + 2..i + 2 + rel_end];
                job.append(inner, 0.0, strike_fmt.clone());
                i = i + 2 + rel_end + 2;
                continue;
            }
        }
        // Markdown link [label](url)
        if bytes[i] == b'[' {
            if let Some(close_bracket) = line[i + 1..].find(']') {
                let after_bracket = i + 1 + close_bracket + 1;
                if bytes.get(after_bracket) == Some(&b'(') {
                    if let Some(close_paren) = line[after_bracket + 1..].find(')') {
                        flush(&mut job, &mut cur, &normal_fmt);
                        let label = &line[i + 1..i + 1 + close_bracket];
                        job.append(label, 0.0, link_fmt.clone());
                        i = after_bracket + 1 + close_paren + 1;
                        continue;
                    }
                }
            }
        }
        // Italic *...*
        if bytes[i] == b'*' {
            if let Some(rel_end) = line[i + 1..].find('*') {
                if rel_end > 0 {
                    flush(&mut job, &mut cur, &normal_fmt);
                    let inner = &line[i + 1..i + 1 + rel_end];
                    job.append(inner, 0.0, italic_fmt.clone());
                    i = i + 1 + rel_end + 1;
                    continue;
                }
            }
        }

        if let Some(ch) = line[i..].chars().next() {
            cur.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    flush(&mut job, &mut cur, &normal_fmt);
    job
}

fn save_color_image_png(path: &std::path::Path, image: &egui::ColorImage) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let w = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, image.width() as u32, image.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let mut raw = Vec::with_capacity(image.pixels.len() * 4);
    for c in &image.pixels {
        raw.extend_from_slice(&c.to_array());
    }
    writer.write_image_data(&raw).map_err(|e| e.to_string())?;
    Ok(())
}

fn clean_model_label(raw: &str) -> String {
    let trimmed = raw.trim();
    // Strip vendor prefix like "deepseek-ai/DeepSeek-V3" -> "DeepSeek-V3"
    let base = trimmed.rsplit('/').next().unwrap_or(trimmed).trim();
    if base.is_empty() {
        "OLD agent".to_string()
    } else {
        base.to_string()
    }
}

fn format_clock(ts_ms: i64) -> String {
    if let Some(dt) = Local.timestamp_millis_opt(ts_ms).single() {
        dt.format("%H:%M").to_string()
    } else {
        String::new()
    }
}

pub fn format_iso_time(iso: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso) {
        dt.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string()
    } else {
        iso.to_string()
    }
}

fn extract_tool_result_text(result: Option<&Value>) -> String {
    let Some(val) = result else {
        return String::new();
    };
    if let Some(s) = val.as_str() {
        return s.to_string();
    }
    if let Some(arr) = val.get("content").and_then(|c| c.as_array()) {
        let parts: Vec<&str> = arr
            .iter()
            .filter_map(|item| {
                if item.get("type").and_then(|t| t.as_str()) == Some("text") {
                    item.get("text").and_then(|t| t.as_str())
                } else {
                    None
                }
            })
            .collect();
        if !parts.is_empty() {
            return parts.join("\n");
        }
    }
    serde_json::to_string_pretty(val).unwrap_or_default()
}

fn summarize_args(args: &Value) -> String {
    if let Some(obj) = args.as_object() {
        for key in ["path", "command", "file"] {
            if let Some(s) = obj.get(key).and_then(|v| v.as_str()) {
                return truncate_middle(s, 60);
            }
        }
    }
    let s = args.to_string();
    if s == "null" || s == "{}" {
        String::new()
    } else {
        truncate_middle(&s, 60)
    }
}

fn truncate_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        return s.to_string();
    }
    let half = max_chars / 2;
    let start: String = chars[..half].iter().collect();
    let end: String = chars[chars.len() - half..].iter().collect();
    format!("{start}...{end}")
}

fn friendly_tool_action(tool: &str) -> &'static str {
    match tool {
        "write" => "请求写入文件",
        "edit" => "请求编辑文件",
        "bash" => "请求执行 PowerShell 命令（具有当前用户权限）",
        "read" => "请求读取项目目录以外的文件",
        _ => "请求调用扩展工具",
    }
}

pub fn classify_connection_error(code: &str, message: &str) -> String {
    let lower = message.to_lowercase();
    if lower.contains("401")
        || lower.contains("403")
        || lower.contains("unauthorized")
        || lower.contains("api key")
        || lower.contains("invalid_api_key")
    {
        return "凭据认证失败：请检查 API 密钥是否正确或已过期。".into();
    }
    if lower.contains("404") || lower.contains("model") || lower.contains("not found") {
        return "地址或模型错误：请检查 API 地址和模型 ID 是否正确。".into();
    }
    if lower.contains("enotfound")
        || lower.contains("econnrefused")
        || lower.contains("timeout")
        || lower.contains("fetch failed")
        || lower.contains("network")
    {
        return "网络连接失败：无法连接到目标 API 地址，请检查网络、代理或服务状态。".into();
    }
    format!("连接测试失败 ({code})。")
}
