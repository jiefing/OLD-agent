use crate::app::{format_iso_time, Agent98App, PendingOp, SettingsTab};
use crate::types::*;
use crate::win98;
use egui::{Color32, Context, Frame, Margin, RichText, ScrollArea, Stroke, TextEdit, Vec2};
use serde_json::json;

pub fn render_dialogs(app: &mut Agent98App, ctx: &Context) {
    if app.settings_open {
        render_settings_window(app, ctx);
    }
    if app.provider_form.fetched_picker_open {
        render_fetched_models_picker_window(app, ctx);
    }
    if app.session_mgr_open {
        render_session_manager_window(app, ctx);
    }
    if app.compact_dialog_open {
        render_compact_window(app, ctx);
    }
    if app.skill_reader.is_some() {
        render_skill_reader_window(app, ctx);
    }
    if app.mcp_form.json_import_open {
        render_mcp_json_import_window(app, ctx);
    }
    if app.help_guide_open {
        render_help_guide_window(app, ctx);
    }
    if app.about_open {
        render_about_window(app, ctx);
    }
}

fn render_settings_window(app: &mut Agent98App, ctx: &Context) {
    let mut open = app.settings_open;
    win98::dialog_window(
        ctx,
        "win98_settings_dialog",
        "设置 - OLD agent 属性",
        &mut open,
        Vec2::new(940.0, 640.0),
        Vec2::new(820.0, 520.0),
        true,
        |ui, keep_open| {
            let tabs = [
                (SettingsTab::Providers, "提供商与模型"),
                (SettingsTab::Proxy, "网络代理"),
                (SettingsTab::Appearance, "外观"),
                (SettingsTab::Skills, "技能 (Skills)"),
                (SettingsTab::Mcp, "MCP 服务"),
                (SettingsTab::Data, "便携数据与信息"),
            ];
            let mut active = app.settings_tab;
            if win98::property_sheet_tabs(ui, &tabs, &mut active) {
                app.settings_tab = active;
                match active {
                    SettingsTab::Proxy => app.call_core("proxy.get", json!({}), PendingOp::ProxyGet),
                    SettingsTab::Appearance => app.call_core("ui.get", json!({}), PendingOp::UiGet),
                    SettingsTab::Skills => app.call_core("skills.list", json!({}), PendingOp::SkillsList),
                    SettingsTab::Mcp => app.call_core("mcp.list", json!({}), PendingOp::McpList),
                    _ => {}
                }
            }

            // Tab sheet body with authentic Win98 raised 3D border
            let sheet_resp = Frame::NONE
                .fill(win98::WIN_BG)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_min_height((ui.available_height() - 38.0).max(320.0));
                    match app.settings_tab {
                        SettingsTab::Providers => render_providers_tab(app, ui),
                        SettingsTab::Proxy => render_proxy_tab(app, ui),
                        SettingsTab::Appearance => render_appearance_tab(app, ui),
                        SettingsTab::Skills => render_skills_tab(app, ui),
                        SettingsTab::Mcp => render_mcp_tab(app, ui),
                        SettingsTab::Data => render_data_tab(app, ui),
                    }
                });
            win98::draw_bevel(ui, sheet_resp.response.rect, false);

            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if win98::button(ui, "关闭").clicked() {
                    *keep_open = false;
                }
            });
        },
    );
    app.settings_open = open;
}

fn render_providers_tab(app: &mut Agent98App, ui: &mut egui::Ui) {
    if app.is_busy() {
        win98::info_banner(ui, "当前有任务正在运行，请先停止任务后再修改或测试提供商配置。");
        ui.add_space(6.0);
    }

    let mut select_provider_id: Option<String> = None;
    let mut load_preset: Option<ProviderItem> = None;
    let mut add_custom = false;
    let mut delete_selected = false;
    let mut do_save = false;
    let mut do_test = false;
    let mut do_fetch_models = false;

    ui.horizontal_top(|ui| {
        // Left column: fixed 270px width for Configured Providers + Pi Built-in Presets
        ui.allocate_ui_with_layout(
            Vec2::new(270.0, ui.available_height()),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                win98::group_box(ui, &format!("已配置提供商 ({})", app.providers.len()), |ui| {
                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                        ScrollArea::vertical()
                            .id_salt("prov_configured_list")
                            .max_height(130.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if app.providers.is_empty() {
                                    ui.label(
                                        RichText::new("暂无已配置提供商，请从下方预设一键导入。")
                                            .small()
                                            .color(win98::WIN_MUTED),
                                    );
                                } else {
                                    for p in &app.providers {
                                        let selected = app.provider_form.selected_id.as_deref() == Some(&p.id);
                                        let key_tag = if p.has_api_key { "[有密钥]" } else { "[无密钥]" };
                                        let proxy_tag = if p.use_proxy { "[代理]" } else { "" };
                                        let label = format!("{}  {}{}", p.name, key_tag, proxy_tag);
                                        if ui.selectable_label(selected, label).clicked() {
                                            select_provider_id = Some(p.id.clone());
                                        }
                                    }
                                }
                            });
                    });
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        if win98::small_button(ui, "+ 自定义").clicked() {
                            add_custom = true;
                        }
                        let can_del = app
                            .provider_form
                            .selected_id
                            .as_ref()
                            .map(|id| app.providers.iter().any(|p| &p.id == id))
                            .unwrap_or(false);
                        if win98::button_enabled(ui, can_del && !app.is_busy(), "删除", false).clicked() {
                            delete_selected = true;
                        }
                    });
                });

                ui.add_space(6.0);
                win98::group_box(ui, &format!("Pi 内置预设 ({} 个，点击导入)", app.presets.len()), |ui| {
                    ui.horizontal(|ui| {
                        ui.label("筛选:");
                        win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                            ui.add(
                                TextEdit::singleline(&mut app.provider_form.preset_search)
                                    .frame(false)
                                    .desired_width(ui.available_width())
                                    .hint_text("硅基流动 / DeepSeek / OpenAI..."),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    let needle = app.provider_form.preset_search.trim().to_lowercase();
                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                        ScrollArea::vertical()
                            .id_salt("prov_presets_list")
                            .max_height(210.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                for preset in &app.presets {
                                    if !needle.is_empty()
                                        && !preset.id.to_lowercase().contains(&needle)
                                        && !preset.name.to_lowercase().contains(&needle)
                                    {
                                        continue;
                                    }
                                    let txt = format!("{} ({} 模型)", preset.name, preset.models.len());
                                    if ui
                                        .selectable_label(false, txt)
                                        .on_hover_text(format!(
                                            "ID: {}\n类型: {}\n地址: {}",
                                            preset.id, preset.api_type, preset.base_url
                                        ))
                                        .clicked()
                                    {
                                        load_preset = Some(preset.clone());
                                    }
                                }
                            });
                    });
                });
            },
        );

        ui.add_space(8.0);

        // Right column: Provider editor
        ui.vertical(|ui| {
            let is_busy = app.is_busy();
            let already_saved = app
                .provider_form
                .draft
                .as_ref()
                .map(|d| app.providers.iter().any(|p| p.id == d.id))
                .unwrap_or(false);

            if let Some(mut draft) = app.provider_form.draft.take() {
                ScrollArea::vertical().id_salt("prov_form_scroll").show(ui, |ui| {
                    win98::group_box(ui, "基本连接信息", |ui| {
                        egui::Grid::new("prov_form_grid")
                            .num_columns(2)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("标识 ID:");
                                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                    ui.add(TextEdit::singleline(&mut draft.id).frame(false).desired_width(300.0));
                                });
                                ui.end_row();

                                ui.label("显示名称:");
                                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                    ui.add(TextEdit::singleline(&mut draft.name).frame(false).desired_width(300.0));
                                });
                                ui.end_row();

                                ui.label("接口类型:");
                                win98::combo_box(
                                    ui,
                                    "prov_api_type_combo",
                                    &mut draft.api_type,
                                    SUPPORTED_API_TYPES,
                                    310.0,
                                );
                                ui.end_row();

                                ui.label("API 地址:");
                                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                    ui.add(TextEdit::singleline(&mut draft.base_url).frame(false).desired_width(380.0));
                                });
                                ui.end_row();

                                ui.label("API 密钥:");
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        let hint = if draft.has_api_key {
                                            "已加密保存，留空保持不变"
                                        } else {
                                            "输入 API Key"
                                        };
                                        win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                            ui.add(
                                                TextEdit::singleline(&mut app.provider_form.api_key_input)
                                                    .frame(false)
                                                    .password(true)
                                                    .desired_width(270.0)
                                                    .hint_text(hint),
                                            );
                                        });
                                        if draft.has_api_key {
                                            win98::checkbox(ui, &mut app.provider_form.clear_api_key, "清除密钥");
                                        }
                                    });
                                    ui.label(
                                        RichText::new("密钥加密保存在 data/credentials，前端不回显明文。")
                                            .small()
                                            .color(win98::WIN_MUTED),
                                    );
                                });
                                ui.end_row();

                                ui.label("网络代理:");
                                ui.horizontal(|ui| {
                                    win98::checkbox(ui, &mut draft.use_proxy, "该提供商请求走网络代理");
                                    let status_txt = if !app.proxy_form.enabled {
                                        "（当前全局代理未启用）"
                                    } else {
                                        "（将使用全局代理）"
                                    };
                                    ui.label(RichText::new(status_txt).small().color(win98::WIN_MUTED));
                                });
                                ui.end_row();
                            });
                    });

                    ui.add_space(6.0);
                    win98::group_box(ui, &format!("模型列表 ({})", draft.models.len()), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if win98::small_button(ui, "+ 添加模型").clicked() {
                                draft.models.push(ModelConfig {
                                    id: String::new(),
                                    name: None,
                                    context_window: 64000,
                                    max_tokens: 4096,
                                    reasoning: false,
                                });
                            }
                            let fetch_label = if app.provider_form.fetching_models {
                                "正在获取模型列表..."
                            } else {
                                "在线获取模型列表"
                            };
                            if win98::button_enabled(
                                ui,
                                !app.provider_form.fetching_models && !draft.base_url.trim().is_empty(),
                                fetch_label,
                                false,
                            )
                            .on_hover_text("调用当前 API 地址的 /models 接口拉取最新可用模型")
                            .clicked()
                            {
                                do_fetch_models = true;
                            }
                        });
                        ui.label(
                            RichText::new("上下文容量用于压缩估算；最大输出须小于上下文容量。")
                                .small()
                                .color(win98::WIN_MUTED),
                        );
                        ui.add_space(4.0);

                        let mut remove_idx: Option<usize> = None;
                        let model_count = draft.models.len();
                        win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                            ui.set_min_width(ui.available_width());
                            ScrollArea::both()
                                .id_salt("prov_models_table")
                                .max_height(190.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    // Fixed-width header row so columns never collapse to header text width
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        ui.add_sized([205.0, 18.0], egui::Label::new(RichText::new("模型 ID").small().strong()));
                                        ui.add_sized([132.0, 18.0], egui::Label::new(RichText::new("显示名").small().strong()));
                                        ui.add_sized([62.0, 18.0], egui::Label::new(RichText::new("上下文").small().strong()));
                                        ui.add_sized([58.0, 18.0], egui::Label::new(RichText::new("最大输出").small().strong()));
                                        ui.add_sized([32.0, 18.0], egui::Label::new(RichText::new("推理").small().strong()));
                                        ui.add_sized([34.0, 18.0], egui::Label::new(RichText::new("操作").small().strong()));
                                    });
                                    ui.separator();

                                    for (i, m) in draft.models.iter_mut().enumerate() {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 5.0;
                                            ui.add_sized([205.0, 22.0], TextEdit::singleline(&mut m.id));
                                            let mut name_buf = m.name.clone().unwrap_or_default();
                                            if ui.add_sized([132.0, 22.0], TextEdit::singleline(&mut name_buf)).changed() {
                                                m.name = if name_buf.trim().is_empty() {
                                                    None
                                                } else {
                                                    Some(name_buf)
                                                };
                                            }
                                            let mut ctx_str = m.context_window.to_string();
                                            if ui.add_sized([62.0, 22.0], TextEdit::singleline(&mut ctx_str)).changed() {
                                                if let Ok(v) = ctx_str.trim().parse::<u64>() {
                                                    m.context_window = v;
                                                }
                                            }
                                            let mut max_str = m.max_tokens.to_string();
                                            if ui.add_sized([58.0, 22.0], TextEdit::singleline(&mut max_str)).changed() {
                                                if let Ok(v) = max_str.trim().parse::<u64>() {
                                                    m.max_tokens = v;
                                                }
                                            }
                                            ui.allocate_ui_with_layout(
                                                Vec2::new(32.0, 22.0),
                                                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                                                |ui| {
                                                    win98::checkbox(ui, &mut m.reasoning, "");
                                                },
                                            );
                                            if win98::small_button_enabled(ui, model_count > 1, "删").clicked() {
                                                remove_idx = Some(i);
                                            }
                                        });
                                        ui.add_space(2.0);
                                    }
                                });
                        });
                        if let Some(i) = remove_idx {
                            draft.models.remove(i);
                        }
                    });

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if win98::button_enabled(ui, !is_busy, "保存提供商", true).clicked() {
                            do_save = true;
                        }
                        if win98::button_enabled(
                            ui,
                            already_saved && !is_busy && !app.provider_form.testing,
                            if app.provider_form.testing { "测试中..." } else { "测试连接" },
                            false,
                        )
                        .clicked()
                        {
                            do_test = true;
                        }
                        ui.label(
                            RichText::new("测试连接会发送极短请求，产生少量 token 消耗。")
                                .small()
                                .color(win98::WIN_MUTED),
                        );
                    });

                    if !app.provider_form.status_msg.is_empty() {
                        ui.add_space(6.0);
                        let bg = if app.provider_form.status_is_err {
                            win98::WIN_ERR_BG
                        } else {
                            Color32::from_rgb(232, 248, 232)
                        };
                        let fg = if app.provider_form.status_is_err {
                            win98::WIN_ERR_BORDER
                        } else {
                            win98::WIN_OK
                        };
                        Frame::NONE
                            .fill(bg)
                            .stroke(Stroke::new(1.0_f32, fg))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(&app.provider_form.status_msg).color(fg));
                            });
                    }
                });
                app.provider_form.draft = Some(draft);
            } else {
                win98::group_box(ui, "配置说明", |ui| {
                    ui.label("请选择左侧已配置提供商，或点击左侧“Pi 内置预设”（包含硅基流动、DeepSeek、OpenAI、Anthropic、Google 等）一键导入。");
                });
            }
        });
    });

    if let Some(id) = select_provider_id {
        app.provider_form.selected_id = Some(id.clone());
        app.provider_form.draft = app.providers.iter().find(|p| p.id == id).cloned();
        app.provider_form.api_key_input.clear();
        app.provider_form.clear_api_key = false;
        app.provider_form.status_msg.clear();
    }

    if let Some(mut preset) = load_preset {
        preset.has_api_key = app
            .providers
            .iter()
            .find(|p| p.id == preset.id)
            .map(|p| p.has_api_key)
            .unwrap_or(false);
        app.provider_form.selected_id = Some(preset.id.clone());
        app.provider_form.status_msg = format!(
            "已加载预设“{}”（含 {} 个模型）。输入 API Key 后可直接点击“在线获取模型列表”或“保存提供商”。",
            preset.name,
            preset.models.len()
        );
        app.provider_form.status_is_err = false;
        app.provider_form.api_key_input.clear();
        app.provider_form.clear_api_key = false;
        app.provider_form.draft = Some(preset);
    }

    if add_custom {
        let id = format!("custom-{}", chrono::Local::now().timestamp() % 100000);
        app.provider_form.selected_id = Some(id.clone());
        app.provider_form.draft = Some(ProviderItem {
            id,
            name: "自定义 OpenAI 兼容".into(),
            api_type: "openai-compatible".into(),
            base_url: "https://api.openai.com/v1".into(),
            models: vec![ModelConfig {
                id: "gpt-4o-mini".into(),
                name: Some("GPT-4o mini".into()),
                context_window: 128000,
                max_tokens: 4096,
                reasoning: false,
            }],
            has_api_key: false,
            use_proxy: false,
        });
        app.provider_form.api_key_input.clear();
        app.provider_form.clear_api_key = false;
        app.provider_form.status_msg.clear();
    }

    if delete_selected {
        if let Some(id) = app.provider_form.selected_id.clone() {
            app.call_core("providers.remove", json!({ "id": id }), PendingOp::ProviderRemove);
        }
    }

    if do_fetch_models {
        if let Some(draft) = app.provider_form.draft.clone() {
            app.provider_form.fetching_models = true;
            app.provider_form.status_msg = "正在从 API 拉取最新模型列表，请稍候...".into();
            app.provider_form.status_is_err = false;
            let mut payload = json!({
                "id": draft.id.trim(),
                "type": draft.api_type,
                "baseUrl": draft.base_url.trim(),
                "useProxy": draft.use_proxy,
            });
            if !app.provider_form.api_key_input.trim().is_empty() {
                payload["apiKey"] = json!(app.provider_form.api_key_input.trim());
            }
            app.call_core("providers.fetchModels", payload, PendingOp::ProviderFetchModels);
        }
    }

    if do_save {
        if let Some(draft) = app.provider_form.draft.clone() {
            let mut payload = json!({
                "id": draft.id.trim(),
                "name": draft.name.trim(),
                "type": draft.api_type,
                "baseUrl": draft.base_url.trim(),
                "models": draft.models,
                "useProxy": draft.use_proxy,
            });
            if app.provider_form.clear_api_key {
                payload["apiKey"] = json!("");
            } else if !app.provider_form.api_key_input.is_empty() {
                payload["apiKey"] = json!(app.provider_form.api_key_input);
            }
            let saved_id = draft.id.trim().to_string();
            app.call_core("providers.save", payload, PendingOp::ProviderSave(saved_id));
        }
    }

    if do_test {
        if let Some(draft) = app.provider_form.draft.clone() {
            app.provider_form.testing = true;
            app.provider_form.status_msg = "正在发送短请求测试连接，请稍候...".into();
            app.provider_form.status_is_err = false;
            let first_model = draft.models.first().map(|m| m.id.clone());
            app.call_core(
                "providers.test",
                json!({ "id": draft.id, "modelId": first_model }),
                PendingOp::ProviderTest,
            );
        }
    }
}

fn render_fetched_models_picker_window(app: &mut Agent98App, ctx: &Context) {
    let mut open = app.provider_form.fetched_picker_open;
    let total = app.provider_form.fetched_models.len();
    win98::dialog_window(
        ctx,
        "win98_fetched_models_picker",
        &format!("选择要导入的模型（共获取 {total} 个）"),
        &mut open,
        Vec2::new(560.0, 460.0),
        Vec2::new(460.0, 360.0),
        true,
        |ui, keep_open| {
            ui.horizontal(|ui| {
                ui.label("搜索:");
                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut app.provider_form.fetched_search)
                            .frame(false)
                            .desired_width(240.0)
                            .hint_text("输入模型名筛选，如 DeepSeek / Qwen / Claude..."),
                    );
                });
                if win98::small_button(ui, "全选筛选结果").clicked() {
                    let needle = app.provider_form.fetched_search.trim().to_lowercase();
                    for m in &app.provider_form.fetched_models {
                        if needle.is_empty() || m.id.to_lowercase().contains(&needle) {
                            app.provider_form.fetched_selected.insert(m.id.clone());
                        }
                    }
                }
                if win98::small_button(ui, "清空勾选").clicked() {
                    app.provider_form.fetched_selected.clear();
                }
            });

            ui.add_space(6.0);
            let needle = app.provider_form.fetched_search.trim().to_lowercase();
            let list_h = (ui.available_height() - 44.0).max(160.0);
            win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                ScrollArea::vertical()
                    .id_salt("fetched_models_scroll")
                    .max_height(list_h)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for m in &app.provider_form.fetched_models {
                            if !needle.is_empty() && !m.id.to_lowercase().contains(&needle) {
                                continue;
                            }
                            let mut checked = app.provider_form.fetched_selected.contains(&m.id);
                            let tag = if m.reasoning { " [推理]" } else { "" };
                            let label = format!("{}  (上下文 {} / 输出 {}){}", m.id, m.context_window, m.max_tokens, tag);
                            if win98::checkbox(ui, &mut checked, label).changed() {
                                if checked {
                                    app.provider_form.fetched_selected.insert(m.id.clone());
                                } else {
                                    app.provider_form.fetched_selected.remove(&m.id);
                                }
                            }
                        }
                    });
            });

            ui.add_space(8.0);
            let sel_count = app.provider_form.fetched_selected.len();
            ui.horizontal(|ui| {
                ui.label(format!("已勾选 {sel_count} 个模型"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if win98::button(ui, "取消").clicked() {
                        *keep_open = false;
                    }
                    if win98::button_enabled(ui, sel_count > 0, "替换当前列表", false).clicked() {
                        let chosen: Vec<ModelConfig> = app
                            .provider_form
                            .fetched_models
                            .iter()
                            .filter(|m| app.provider_form.fetched_selected.contains(&m.id))
                            .cloned()
                            .collect();
                        if let Some(draft) = app.provider_form.draft.as_mut() {
                            draft.models = chosen;
                        }
                        app.provider_form.status_msg = format!("已替换为所选的 {sel_count} 个模型，请点击“保存提供商”。");
                        app.provider_form.status_is_err = false;
                        *keep_open = false;
                    }
                    if win98::button_enabled(ui, sel_count > 0, "合并到列表", true).clicked() {
                        let chosen: Vec<ModelConfig> = app
                            .provider_form
                            .fetched_models
                            .iter()
                            .filter(|m| app.provider_form.fetched_selected.contains(&m.id))
                            .cloned()
                            .collect();
                        if let Some(draft) = app.provider_form.draft.as_mut() {
                            let mut added = 0;
                            for m in chosen {
                                if !draft.models.iter().any(|x| x.id == m.id) {
                                    draft.models.push(m);
                                    added += 1;
                                }
                            }
                            app.provider_form.status_msg = format!("已新增合并 {added} 个模型，请点击“保存提供商”。");
                            app.provider_form.status_is_err = false;
                        }
                        *keep_open = false;
                    }
                });
            });
        },
    );
    app.provider_form.fetched_picker_open = open;
}

fn render_proxy_tab(app: &mut Agent98App, ui: &mut egui::Ui) {
    win98::info_banner(
        ui,
        "在此配置全局网络代理。只有当某个提供商在“提供商与模型”中勾选“该提供商请求走网络代理”时，其对话、测试连接与获取模型列表才会通过此代理。",
    );
    ui.add_space(8.0);

    let mut do_save = false;
    let mut do_test = false;

    win98::group_box(ui, "代理服务器设置", |ui| {
        egui::Grid::new("proxy_form_grid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                ui.label("总开关:");
                win98::checkbox(ui, &mut app.proxy_form.enabled, "启用网络代理");
                ui.end_row();

                ui.label("代理地址:");
                ui.vertical(|ui| {
                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                        ui.add(
                            TextEdit::singleline(&mut app.proxy_form.url)
                                .frame(false)
                                .desired_width(380.0)
                                .hint_text("http://127.0.0.1:7890 或 socks5://127.0.0.1:7891"),
                        );
                    });
                    ui.label(
                        RichText::new("支持 HTTP / HTTPS / SOCKS5 代理协议（例如 Clash / v2rayN / 本地代理端口）。")
                            .small()
                            .color(win98::WIN_MUTED),
                    );
                });
                ui.end_row();
            });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if win98::button_enabled(ui, !app.is_busy(), "保存代理设置", true).clicked() {
                do_save = true;
            }
            if win98::button_enabled(
                ui,
                !app.proxy_form.testing && !app.proxy_form.url.trim().is_empty(),
                if app.proxy_form.testing { "测试中..." } else { "测试代理连通性" },
                false,
            )
            .clicked()
            {
                do_test = true;
            }
        });

        if !app.proxy_form.status_msg.is_empty() {
            ui.add_space(8.0);
            let bg = if app.proxy_form.status_is_err {
                win98::WIN_ERR_BG
            } else {
                Color32::from_rgb(232, 248, 232)
            };
            let fg = if app.proxy_form.status_is_err {
                win98::WIN_ERR_BORDER
            } else {
                win98::WIN_OK
            };
            Frame::NONE
                .fill(bg)
                .stroke(Stroke::new(1.0_f32, fg))
                .inner_margin(Margin::same(6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&app.proxy_form.status_msg).color(fg));
                });
        }
    });

    ui.add_space(8.0);
    win98::group_box(ui, "各提供商代理状态概览", |ui| {
        if app.providers.is_empty() {
            ui.label(RichText::new("暂无已配置提供商。").color(win98::WIN_MUTED));
        } else {
            for p in &app.providers {
                let state_str = if !p.use_proxy {
                    "直连 (不走代理)"
                } else if app.proxy_form.enabled {
                    "走代理 (已生效)"
                } else {
                    "已勾选走代理 (但总开关未启用)"
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&p.name).strong());
                    ui.label(RichText::new(format!("— {state_str}")).color(if p.use_proxy && app.proxy_form.enabled { win98::WIN_NAVY } else { win98::WIN_MUTED }));
                });
            }
        }
    });

    if do_save {
        app.call_core(
            "proxy.save",
            json!({
                "enabled": app.proxy_form.enabled,
                "url": app.proxy_form.url.trim(),
            }),
            PendingOp::ProxySave,
        );
    }
    if do_test {
        app.proxy_form.testing = true;
        app.proxy_form.status_msg = "正在测试代理端口连通性...".into();
        app.proxy_form.status_is_err = false;
        app.call_core(
            "proxy.test",
            json!({ "url": app.proxy_form.url.trim() }),
            PendingOp::ProxyTest,
        );
    }
}

fn render_skills_tab(app: &mut Agent98App, ui: &mut egui::Ui) {
    win98::info_banner(
        ui,
        "导入的技能会复制到 data/skills 并默认禁用；仅启用技能的简介和路径会进入上下文，正文按需读取以节省 token。",
    );
    ui.add_space(6.0);

    if win98::button_enabled(ui, !app.is_busy(), "+ 导入本地技能文件夹...", true).clicked() {
        if let Some(dir) = rfd::FileDialog::new()
            .set_title("选择包含 SKILL.md 的技能文件夹")
            .pick_folder()
        {
            let path = dir.to_string_lossy().to_string();
            app.call_core("skills.import", json!({ "path": path }), PendingOp::SkillImport);
        }
    }

    ui.add_space(6.0);
    let skills = app.skills.clone();
    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
        ui.set_min_height(330.0);
        ScrollArea::vertical()
            .id_salt("skills_table_scroll")
            .max_height(330.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if skills.is_empty() {
                    ui.label(RichText::new("暂无已导入的技能。").color(win98::WIN_MUTED));
                } else {
                    egui::Grid::new("skills_grid")
                        .num_columns(4)
                        .spacing([8.0, 6.0])
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label(RichText::new("启用").strong());
                            ui.label(RichText::new("名称").strong());
                            ui.label(RichText::new("简介").strong());
                            ui.label(RichText::new("操作").strong());
                            ui.end_row();

                            for s in skills {
                                let mut enabled = s.enabled;
                                if win98::checkbox(ui, &mut enabled, "").changed() {
                                    app.call_core(
                                        "skills.enable",
                                        json!({ "id": s.id, "enabled": enabled }),
                                        PendingOp::SkillEnable,
                                    );
                                }
                                ui.label(RichText::new(&s.name).strong());
                                ui.label(&s.description).on_hover_text(&s.path);
                                ui.horizontal(|ui| {
                                    if win98::small_button(ui, "说明").clicked() {
                                        app.call_core(
                                            "skills.read",
                                            json!({ "id": s.id }),
                                            PendingOp::SkillRead(s.name.clone()),
                                        );
                                    }
                                    if win98::small_button(ui, "定位").clicked() {
                                        Agent98App::open_in_explorer(&s.path);
                                    }
                                    if win98::button_enabled(ui, !app.is_busy(), "移除", false).clicked() {
                                        app.call_core("skills.remove", json!({ "id": s.id }), PendingOp::SkillRemove);
                                    }
                                });
                                ui.end_row();
                            }
                        });
                }
            });
    });

    if !app.skill_status_msg.is_empty() {
        ui.add_space(6.0);
        let col = if app.skill_status_err { win98::WIN_ERR_BORDER } else { win98::WIN_OK };
        ui.label(RichText::new(&app.skill_status_msg).color(col));
    }
}

fn render_mcp_tab(app: &mut Agent98App, ui: &mut egui::Ui) {
    let mut select_mcp: Option<McpItem> = None;
    let mut add_new = false;
    let mut del_id: Option<String> = None;
    let mut do_save = false;
    let mut do_test = false;

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(250.0, ui.available_height()),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                win98::group_box(ui, &format!("MCP 服务 ({})", app.mcps.len()), |ui| {
                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                        ui.set_min_height(330.0);
                        ScrollArea::vertical()
                            .id_salt("mcp_list_scroll")
                            .max_height(330.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if app.mcps.is_empty() {
                                    ui.label(RichText::new("暂无 MCP 服务").small().color(win98::WIN_MUTED));
                                } else {
                                    for m in &app.mcps {
                                        let selected = app.mcp_form.selected_id.as_deref() == Some(&m.id);
                                        let st = if !m.enabled {
                                            "禁用"
                                        } else {
                                            m.state.as_deref().unwrap_or("待连接")
                                        };
                                        if ui.selectable_label(selected, format!("{} [{}]", m.name, st)).clicked() {
                                            select_mcp = Some(m.clone());
                                        }
                                    }
                                }
                            });
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if win98::small_button(ui, "+ 添加").clicked() {
                            add_new = true;
                        }
                        if win98::small_button(ui, "导入 JSON").clicked() {
                            app.mcp_form.json_import_open = true;
                        }
                        let can_del = app
                            .mcp_form
                            .selected_id
                            .as_ref()
                            .map(|id| app.mcps.iter().any(|m| &m.id == id))
                            .unwrap_or(false);
                        if win98::button_enabled(ui, can_del && !app.is_busy(), "删除", false).clicked() {
                            del_id = app.mcp_form.selected_id.clone();
                        }
                    });
                });
            },
        );

        ui.add_space(8.0);

        ui.vertical(|ui| {
            let is_busy = app.is_busy();
            let saved = app
                .mcp_form
                .draft
                .as_ref()
                .map(|d| app.mcps.iter().any(|m| m.id == d.id))
                .unwrap_or(false);
            if let Some(mut draft) = app.mcp_form.draft.take() {
                ScrollArea::vertical().id_salt("mcp_form_scroll").show(ui, |ui| {
                    win98::group_box(ui, "服务配置", |ui| {
                        egui::Grid::new("mcp_form_grid")
                            .num_columns(2)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("标识 ID:");
                                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                    ui.add(TextEdit::singleline(&mut draft.id).frame(false).desired_width(240.0));
                                });
                                ui.end_row();

                                ui.label("服务名称:");
                                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                    ui.add(TextEdit::singleline(&mut draft.name).frame(false).desired_width(240.0));
                                });
                                ui.end_row();

                                ui.label("传输类型:");
                                ui.horizontal(|ui| {
                                    let transports = [
                                        ("stdio", "本地命令 (stdio)"),
                                        ("http", "远程 (Streamable HTTP)"),
                                    ];
                                    win98::combo_box(ui, "mcp_transport_combo", &mut draft.transport, &transports, 195.0);
                                    win98::checkbox(ui, &mut draft.enabled, "启用服务");
                                });
                                ui.end_row();

                                if draft.transport == "stdio" {
                                    ui.label("命令:");
                                    let cmd = draft.command.get_or_insert_with(String::new);
                                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                        ui.add(TextEdit::singleline(cmd).frame(false).desired_width(280.0).hint_text("例如 node"));
                                    });
                                    ui.end_row();

                                    ui.label("参数(每行1个):");
                                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                        ui.add(TextEdit::multiline(&mut app.mcp_form.args_text).frame(false).desired_rows(2).desired_width(320.0));
                                    });
                                    ui.end_row();

                                    ui.label("环境变量:");
                                } else {
                                    ui.label("服务地址:");
                                    let url = draft.url.get_or_insert_with(String::new);
                                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                        ui.add(TextEdit::singleline(url).frame(false).desired_width(320.0).hint_text("https://example.com/mcp"));
                                    });
                                    ui.end_row();

                                    ui.label("请求头:");
                                }

                                ui.vertical(|ui| {
                                    let hint = if !draft.secret_fields.is_empty() {
                                        format!("已保存字段: {}（留空保持不变）", draft.secret_fields.join(", "))
                                    } else {
                                        "每行一个 KEY=VALUE（加密保存）".into()
                                    };
                                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                        ui.add(
                                            TextEdit::multiline(&mut app.mcp_form.secrets_text)
                                                .frame(false)
                                                .desired_rows(2)
                                                .desired_width(320.0)
                                                .hint_text(hint),
                                        );
                                    });
                                    win98::checkbox(ui, &mut app.mcp_form.clear_secrets, "清空已保存的敏感字段");
                                });
                                ui.end_row();
                            });
                    });

                    ui.add_space(6.0);
                    win98::group_box(ui, &format!("允许暴露给模型的工具 ({})", draft.allowed_tools.len()), |ui| {
                        if !app.mcp_form.discovered_tools.is_empty() {
                            win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                                ScrollArea::vertical().id_salt("mcp_tools_chk").max_height(120.0).show(ui, |ui| {
                                    for t in &app.mcp_form.discovered_tools {
                                        let mut allowed = draft.allowed_tools.contains(&t.name);
                                        let label = match &t.description {
                                            Some(d) if !d.is_empty() => format!("{} — {}", t.name, d),
                                            _ => t.name.clone(),
                                        };
                                        if win98::checkbox(ui, &mut allowed, label).changed() {
                                            if allowed {
                                                if !draft.allowed_tools.contains(&t.name) {
                                                    draft.allowed_tools.push(t.name.clone());
                                                }
                                            } else {
                                                draft.allowed_tools.retain(|x| x != &t.name);
                                            }
                                        }
                                    }
                                });
                            });
                        } else {
                            let summary = if draft.allowed_tools.is_empty() {
                                "无（空列表不会向模型暴露任何工具，点击下方“测试连接并发现工具”加载）".into()
                            } else {
                                draft.allowed_tools.join(", ")
                            };
                            ui.label(RichText::new(summary).small().color(win98::WIN_MUTED));
                        }
                    });

                    if let Some(err) = &draft.error {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("上次连接错误：{err}")).small().color(win98::WIN_ERR_BORDER));
                    }

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if win98::button_enabled(ui, !is_busy, "保存配置", true).clicked() {
                            do_save = true;
                        }
                        if win98::button_enabled(
                            ui,
                            saved && !is_busy && !app.mcp_form.testing,
                            if app.mcp_form.testing { "连接中..." } else { "测试连接并发现工具" },
                            false,
                        )
                        .clicked()
                        {
                            do_test = true;
                        }
                    });

                    if !app.mcp_form.status_msg.is_empty() {
                        ui.add_space(6.0);
                        let col = if app.mcp_form.status_is_err { win98::WIN_ERR_BORDER } else { win98::WIN_OK };
                        ui.label(RichText::new(&app.mcp_form.status_msg).color(col));
                    }
                });
                app.mcp_form.draft = Some(draft);
            } else {
                win98::group_box(ui, "MCP 说明", |ui| {
                    ui.label("请选择左侧 MCP 服务，或点击“+ 添加” / “导入 JSON”。");
                });
            }
        });
    });

    if let Some(m) = select_mcp {
        app.select_mcp_into_form(m);
        app.mcp_form.status_msg.clear();
    }
    if add_new {
        let item = McpItem {
            id: format!("mcp-{}", chrono::Local::now().timestamp() % 100000),
            name: "新 MCP 服务".into(),
            enabled: false,
            allowed_tools: Vec::new(),
            transport: "stdio".into(),
            command: Some("node".into()),
            args: Some(Vec::new()),
            url: None,
            state: None,
            error: None,
            tool_count: None,
            secret_fields: Vec::new(),
        };
        app.select_mcp_into_form(item);
        app.mcp_form.status_msg.clear();
    }
    if let Some(id) = del_id {
        app.call_core("mcp.remove", json!({ "id": id }), PendingOp::McpRemove);
    }
    if do_save {
        if let Some(draft) = app.mcp_form.draft.clone() {
            let mut payload = json!({
                "id": draft.id.trim(),
                "name": draft.name.trim(),
                "enabled": draft.enabled,
                "allowedTools": draft.allowed_tools,
                "transport": draft.transport,
            });
            let secrets = parse_kv_lines(&app.mcp_form.secrets_text);
            if draft.transport == "stdio" {
                let args: Vec<String> = app
                    .mcp_form
                    .args_text
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
                payload["command"] = json!(draft.command.unwrap_or_default().trim());
                payload["args"] = json!(args);
                if app.mcp_form.clear_secrets {
                    payload["env"] = json!({});
                } else if !secrets.is_empty() {
                    payload["env"] = json!(secrets);
                }
            } else {
                payload["url"] = json!(draft.url.unwrap_or_default().trim());
                if app.mcp_form.clear_secrets {
                    payload["headers"] = json!({});
                } else if !secrets.is_empty() {
                    payload["headers"] = json!(secrets);
                }
            }
            let saved_id = draft.id.trim().to_string();
            app.call_core("mcp.save", payload, PendingOp::McpSave(saved_id));
        }
    }
    if do_test {
        if let Some(draft) = app.mcp_form.draft.clone() {
            app.mcp_form.testing = true;
            app.mcp_form.status_msg = "正在连接 MCP 服务并发现工具（超时 15 秒）...".into();
            app.mcp_form.status_is_err = false;
            app.call_core("mcp.test", json!({ "id": draft.id }), PendingOp::McpTest(draft.id));
        }
    }
}

fn render_appearance_tab(app: &mut Agent98App, ui: &mut egui::Ui) {
    win98::group_box(ui, "会话背景颜色", |ui| {
        ui.label("选择对话窗口的背景颜色（立即生效并保存到便携目录 data/ui.json）：");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for &(key, label) in win98::CHAT_BG_PRESETS {
                let col = win98::chat_bg_color(key);
                let is_active = app.chat_background == key;
                ui.vertical(|ui| {
                    let (swatch_rect, resp) = ui.allocate_exact_size(Vec2::new(72.0, 38.0), egui::Sense::click());
                    ui.painter().rect_filled(swatch_rect, egui::CornerRadius::ZERO, col);
                    if is_active {
                        ui.painter().rect_stroke(
                            swatch_rect,
                            egui::CornerRadius::ZERO,
                            Stroke::new(2.0_f32, win98::WIN_NAVY),
                            egui::StrokeKind::Inside,
                        );
                    } else {
                        win98::draw_bevel(ui, swatch_rect, true);
                    }
                    let mut checked = is_active;
                    let chk_resp = win98::checkbox(ui, &mut checked, label);
                    if (resp.clicked() || chk_resp.changed()) && app.chat_background != key {
                        app.chat_background = key.to_string();
                        app.call_core("ui.save", json!({ "chatBackground": key }), PendingOp::UiSave);
                    }
                });
            }
        });

        ui.add_space(12.0);
        ui.label("预览效果：");
        ui.add_space(4.0);
        let preview_bg = win98::chat_bg_color(&app.chat_background);
        win98::sunken_box(ui, preview_bg, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("你:").color(win98::WIN_BLACK));
            ui.label("  请帮我写一段简短的 Python 代码。");
            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);
            ui.label(RichText::new("DeepSeek-V3:").color(win98::WIN_NAVY));
            ui.label("  好的，这是在当前背景色下的正文与代码显示效果。");
        });
    });
}

fn render_data_tab(app: &mut Agent98App, ui: &mut egui::Ui) {
    win98::group_box(ui, "便携运行环境", |ui| {
        if let Some(info) = &app.app_info {
            egui::Grid::new("data_info_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("应用版本:").strong());
                    ui.label(&info.version);
                    ui.end_row();
                    ui.label(RichText::new("内置 Pi SDK:").strong());
                    ui.label(&info.pi_version);
                    ui.end_row();
                    ui.label(RichText::new("界面引擎:").strong());
                    ui.label("纯原生 Rust (eframe/egui)，零浏览器内核");
                    ui.end_row();
                    ui.label(RichText::new("程序根目录:").strong());
                    ui.label(RichText::new(&info.app_root).monospace());
                    ui.end_row();
                    ui.label(RichText::new("便携数据目录:").strong());
                    ui.label(RichText::new(&info.data_root).monospace());
                    ui.end_row();
                    ui.label(RichText::new("凭据保护模式:").strong());
                    ui.label(RichText::new(&info.credential_mode).monospace());
                    ui.end_row();
                });
            ui.add_space(8.0);
            if win98::button(ui, "在资源管理器中打开数据目录").clicked() {
                Agent98App::open_in_explorer(&info.data_root);
            }
        }
    });
    ui.add_space(8.0);
    win98::group_box(ui, "迁移与更新说明", |ui| {
        ui.label("- 所有配置、加密凭据、历史会话、已导入技能和缓存均保存在 data/ 内，不读取也不写入全局 Pi 目录。");
        ui.label("- 升级版本时保留 data/ 文件夹，替换其余文件即可保留全部历史数据。");
        ui.label("- 移动程序目录或跨机迁移时请一并保留 data/credentials/；请勿将 data/ 分享到公开仓库。");
    });
}

fn render_session_manager_window(app: &mut Agent98App, ctx: &Context) {
    let mut open = app.session_mgr_open;
    win98::dialog_window(
        ctx,
        "win98_sessions_dialog",
        "项目与历史会话",
        &mut open,
        Vec2::new(740.0, 540.0),
        Vec2::new(620.0, 440.0),
        true,
        |ui, keep_open| {
            let current_proj = app
                .active_session
                .as_ref()
                .map(|s| s.project.clone())
                .unwrap_or_else(|| app.selected_project.clone());

            win98::group_box(ui, "项目目录", |ui| {
                ui.horizontal(|ui| {
                    let mut proj_ro = if current_proj.is_empty() {
                        "尚未选择项目文件夹".to_string()
                    } else {
                        current_proj.clone()
                    };
                    win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                        ui.add_enabled(false, TextEdit::singleline(&mut proj_ro).frame(false).desired_width(350.0));
                    });
                    if win98::button(ui, "选择文件夹...").clicked() {
                        app.pick_directory_and_select();
                    }
                    if win98::button_enabled(ui, !current_proj.is_empty() && !app.is_busy(), "为此项目新建会话", true).clicked() {
                        app.create_session_for_project(current_proj.clone());
                        *keep_open = false;
                    }
                });

                ui.add_space(4.0);
                ui.label(RichText::new("最近项目（点击切换）:").small().color(win98::WIN_MUTED));
                let projects = app.projects.clone();
                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                    ScrollArea::vertical().id_salt("recent_proj_scroll").max_height(84.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if projects.is_empty() {
                            ui.label(RichText::new("暂无最近项目").small().color(win98::WIN_MUTED));
                        } else {
                            for p in projects {
                                if ui.selectable_label(p == current_proj, &p).clicked() {
                                    app.select_project(p);
                                }
                            }
                        }
                    });
                });
            });

            ui.add_space(8.0);
            win98::group_box(ui, "历史会话", |ui| {
                win98::checkbox(ui, &mut app.session_filter_project, "仅显示当前项目的会话");
                ui.add_space(4.0);

                let mut sessions = app.sessions.clone();
                sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                if app.session_filter_project && !current_proj.is_empty() {
                    sessions.retain(|s| s.project == current_proj);
                }

                let active_id = app.active_session.as_ref().map(|s| s.id.clone());
                win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                    ui.set_min_height(210.0);
                    ScrollArea::vertical().id_salt("sessions_table_scroll").max_height(220.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if sessions.is_empty() {
                            ui.label(RichText::new("暂无历史会话").color(win98::WIN_MUTED));
                        } else {
                            egui::Grid::new("sessions_grid")
                                .num_columns(4)
                                .spacing([8.0, 5.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label(RichText::new("项目路径").strong());
                                    ui.label(RichText::new("模型").strong());
                                    ui.label(RichText::new("最近更新").strong());
                                    ui.label(RichText::new("操作").strong());
                                    ui.end_row();

                                    for s in sessions {
                                        let is_cur = active_id.as_deref() == Some(&s.id);
                                        ui.label(RichText::new(&s.project).monospace().small());
                                        ui.label(RichText::new(&s.model_id).monospace().small());
                                        ui.label(RichText::new(format_iso_time(&s.updated_at)).small());
                                        ui.horizontal(|ui| {
                                            if win98::button_enabled(ui, !app.is_busy(), if is_cur { "当前" } else { "打开" }, false).clicked() {
                                                app.open_session(s.id.clone());
                                                *keep_open = false;
                                            }
                                            if win98::button_enabled(ui, !app.is_busy(), "重定位", false).clicked() {
                                                app.relocate_session(s.id.clone(), Some(&s.project));
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                        }
                    });
                });
            });

            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if win98::button(ui, "关闭").clicked() {
                    *keep_open = false;
                }
            });
        },
    );
    app.session_mgr_open = open;
}

fn render_compact_window(app: &mut Agent98App, ctx: &Context) {
    let mut open = app.compact_dialog_open;
    win98::dialog_window(
        ctx,
        "win98_compact_dialog",
        "压缩上下文",
        &mut open,
        Vec2::new(470.0, 240.0),
        Vec2::new(420.0, 220.0),
        false,
        |ui, keep_open| {
            win98::info_banner(
                ui,
                "手动压缩会调用当前模型生成摘要，计入模型 token 用量；已保存的界面历史聊天记录不会被删除。",
            );
            ui.add_space(6.0);
            ui.label("可选压缩指引（留空使用默认策略）：");
            win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                ui.add(
                    TextEdit::multiline(&mut app.compact_instructions)
                        .frame(false)
                        .desired_rows(4)
                        .desired_width(ui.available_width())
                        .hint_text("例如：重点保留已修改的文件路径和待办事项..."),
                );
            });
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if win98::button(ui, "取消").clicked() {
                    *keep_open = false;
                }
                if win98::primary_button(ui, "开始压缩").clicked() {
                    let instr = app.compact_instructions.trim().to_string();
                    app.compact_instructions.clear();
                    app.start_compact(instr);
                    *keep_open = false;
                }
            });
        },
    );
    app.compact_dialog_open = open;
}

fn render_skill_reader_window(app: &mut Agent98App, ctx: &Context) {
    let Some((name, content)) = app.skill_reader.clone() else {
        return;
    };
    let mut open = true;
    win98::dialog_window(
        ctx,
        "win98_skill_reader",
        &format!("技能说明 - {name}"),
        &mut open,
        Vec2::new(620.0, 460.0),
        Vec2::new(460.0, 320.0),
        true,
        |ui, keep_open| {
            win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                ScrollArea::vertical().max_height(370.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&content).monospace().size(12.5));
                });
            });
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if win98::button(ui, "关闭").clicked() {
                    *keep_open = false;
                }
            });
        },
    );
    if !open {
        app.skill_reader = None;
    }
}

fn render_mcp_json_import_window(app: &mut Agent98App, ctx: &Context) {
    let mut open = app.mcp_form.json_import_open;
    win98::dialog_window(
        ctx,
        "win98_mcp_json_import",
        "导入 MCP JSON 配置",
        &mut open,
        Vec2::new(500.0, 340.0),
        Vec2::new(420.0, 280.0),
        true,
        |ui, keep_open| {
            ui.label("粘贴包含顶层 mcpServers 对象的 JSON。导入的服务默认禁用，不会立即启动进程。");
            ui.add_space(4.0);
            win98::sunken_box(ui, win98::WIN_WHITE, |ui| {
                ui.add(
                    TextEdit::multiline(&mut app.mcp_form.json_import_text)
                        .frame(false)
                        .desired_rows(10)
                        .desired_width(ui.available_width())
                        .code_editor(),
                );
            });
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if win98::button(ui, "取消").clicked() {
                    *keep_open = false;
                }
                if win98::primary_button(ui, "导入").clicked() {
                    let raw = app.mcp_form.json_import_text.trim().to_string();
                    app.call_core("mcp.import", json!({ "json": raw }), PendingOp::McpImport);
                }
            });
        },
    );
    app.mcp_form.json_import_open = open;
}

fn render_help_guide_window(app: &mut Agent98App, ctx: &Context) {
    let mut open = app.help_guide_open;
    win98::dialog_window(
        ctx,
        "win98_help_guide",
        "快速使用说明",
        &mut open,
        Vec2::new(480.0, 260.0),
        Vec2::new(420.0, 230.0),
        false,
        |ui, keep_open| {
            win98::group_box(ui, "上手步骤", |ui| {
                ui.label("1. 点击顶部菜单“设置 → 提供商与模型”，在左侧预设中选择提供商（如硅基流动、DeepSeek、OpenAI、Anthropic 等），输入 API Key 后可点击“在线获取模型列表”或直接保存。");
                ui.add_space(4.0);
                ui.label("2. 点击菜单“项目 → 选择项目文件夹...”选择本地项目目录。");
                ui.add_space(4.0);
                ui.label("3. 在底部输入框输入需求，按 Enter 发送（Shift+Enter 换行）。");
                ui.add_space(4.0);
                ui.label("4. 涉及写入文件、执行命令或调用 MCP 工具时，下方会弹出黄色确认栏，由您逐次允许或拒绝。");
                ui.add_space(4.0);
                ui.label("5. 运行中随时点击“停止”中断任务；重启程序后会自动恢复最近会话。");
            });
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if win98::primary_button(ui, "知道了").clicked() {
                    *keep_open = false;
                }
            });
        },
    );
    app.help_guide_open = open;
}

fn render_about_window(app: &mut Agent98App, ctx: &Context) {
    let mut open = app.about_open;
    win98::dialog_window(
        ctx,
        "win98_about_dialog",
        "关于 OLD agent",
        &mut open,
        Vec2::new(420.0, 200.0),
        Vec2::new(380.0, 180.0),
        false,
        |ui, keep_open| {
            let ver = app.app_info.as_ref().map(|i| i.version.as_str()).unwrap_or("0.1.0");
            let pi_ver = app.app_info.as_ref().map(|i| i.pi_version.as_str()).unwrap_or("1.7.0");
            win98::group_box(ui, "程序信息", |ui| {
                ui.label(RichText::new("OLD agent").heading().strong().color(win98::WIN_NAVY));
                ui.label(format!("版本：{ver} · 内置 Pi SDK {pi_ver}"));
                ui.label("界面：纯原生 Rust (eframe/egui)，零浏览器内核");
                ui.add_space(4.0);
                ui.label("极简、直接、节省 token。所有配置、加密凭据与历史会话均便携保存在程序目录的 data/ 中。");
            });
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if win98::primary_button(ui, "确定").clicked() {
                    *keep_open = false;
                }
            });
        },
    );
    app.about_open = open;
}

fn parse_kv_lines(raw: &str) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let k = k.trim();
            if !k.is_empty() {
                out.insert(k.to_string(), v.trim().to_string());
            }
        }
    }
    out
}
