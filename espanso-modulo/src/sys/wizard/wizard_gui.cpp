///////////////////////////////////////////////////////////////////////////
// C++ code generated with wxFormBuilder (version Oct 26 2018)
// http://www.wxformbuilder.org/
//
// PLEASE DO *NOT* EDIT THIS FILE!
///////////////////////////////////////////////////////////////////////////

#define _UNICODE

#include "wizard_gui.h"

///////////////////////////////////////////////////////////////////////////

WizardFrame::WizardFrame(wxWindow *parent, wxWindowID id, const wxString &title,
                         const wxPoint &pos, const wxSize &size, long style)
    : wxFrame(parent, id, title, pos, size, style) {
    this->SetSizeHints(wxDefaultSize, wxDefaultSize);
    this->SetBackgroundColour(wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    check_timer.SetOwner(this, wxID_ANY);
    check_timer.Start(500);

    wxBoxSizer *bSizer1;
    bSizer1 = new wxBoxSizer(wxVERTICAL);

    m_simplebook =
        new wxSimplebook(this, wxID_ANY, wxDefaultPosition, wxDefaultSize, 0);
    welcome_panel = new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition,
                                wxDefaultSize, wxTAB_TRAVERSAL);
    welcome_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer13;
    bSizer13 = new wxBoxSizer(wxVERTICAL);

    m_scrolledWindow2 =
        new wxScrolledWindow(welcome_panel, wxID_ANY, wxDefaultPosition,
                             wxDefaultSize, wxHSCROLL | wxVSCROLL);
    m_scrolledWindow2->SetScrollRate(5, 5);
    wxBoxSizer *bSizer2;
    bSizer2 = new wxBoxSizer(wxVERTICAL);

    welcome_image =
        new wxStaticBitmap(m_scrolledWindow2, wxID_ANY, wxNullBitmap,
                           wxDefaultPosition, wxSize(256, 256), 0);
    welcome_image->SetMinSize(wxSize(256, 256));

    bSizer2->Add(welcome_image, 0, wxALIGN_CENTER | wxALL, 0);

    welcome_title_text = new wxStaticText(
        m_scrolledWindow2, wxID_ANY, wxString::FromUTF8("欢迎使用 Espanso！"),
        wxDefaultPosition, wxDefaultSize, 0);
    welcome_title_text->Wrap(-1);
    welcome_title_text->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT,
                                       wxFONTSTYLE_NORMAL, wxFONTWEIGHT_BOLD,
                                       false, wxEmptyString));

    bSizer2->Add(welcome_title_text, 0, wxALIGN_CENTER_HORIZONTAL | wxTOP, 20);

    welcome_version_text = new wxStaticText(
        m_scrolledWindow2, wxID_ANY, wxString::FromUTF8("（版本 1.2.3）"),
        wxDefaultPosition, wxDefaultSize, 0);
    welcome_version_text->Wrap(-1);
    bSizer2->Add(welcome_version_text, 0, wxALIGN_CENTER_HORIZONTAL | wxALL, 5);

    bSizer2->Add(0, 20, 0, 0, 5);

    welcome_description_text = new wxStaticText(
        m_scrolledWindow2, wxID_ANY,
        wxString::FromUTF8(
            "本向导将帮助你快速上手 Espanso。\n\n准备好后，请点击“开始”。"),
        wxDefaultPosition, wxDefaultSize, 0);
    welcome_description_text->Wrap(-1);
    bSizer2->Add(welcome_description_text, 0, wxALL, 10);

    bSizer2->Add(0, 0, 1, wxEXPAND, 5);

    m_scrolledWindow2->SetSizer(bSizer2);
    m_scrolledWindow2->Layout();
    bSizer2->Fit(m_scrolledWindow2);
    bSizer13->Add(m_scrolledWindow2, 1, wxEXPAND | wxALL, 5);

    welcome_start_button =
        new wxButton(welcome_panel, wxID_ANY, wxString::FromUTF8("开始"),
                     wxDefaultPosition, wxDefaultSize, 0);

    welcome_start_button->SetDefault();
    bSizer13->Add(welcome_start_button, 0, wxALIGN_RIGHT | wxALL, 10);

    welcome_panel->SetSizer(bSizer13);
    welcome_panel->Layout();
    bSizer13->Fit(welcome_panel);
    m_simplebook->AddPage(welcome_panel, wxT("a page"), false);
    move_bundle_panel = new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition,
                                    wxDefaultSize, wxTAB_TRAVERSAL);
    move_bundle_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer22;
    bSizer22 = new wxBoxSizer(wxVERTICAL);

    move_bundle_title = new wxStaticText(
        move_bundle_panel, wxID_ANY,
        wxString::FromUTF8("请移动至 /Applications 文件夹"),
        wxDefaultPosition, wxDefaultSize, 0);
    move_bundle_title->Wrap(-1);
    move_bundle_title->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT,
                                      wxFONTSTYLE_NORMAL, wxFONTWEIGHT_BOLD,
                                      false, wxEmptyString));

    bSizer22->Add(move_bundle_title, 0, wxALIGN_CENTER_HORIZONTAL | wxTOP, 20);

    bSizer22->Add(0, 20, 0, 0, 5);

    move_bundle_description = new wxStaticText(
        move_bundle_panel, wxID_ANY,
        wxString::FromUTF8(
            "Espanso 当前未在根目录的“应用程序（/Applications）”文件夹中运行，"
            "这会导致它无法正常工作。\n\n请将 Espanso.app 移动到根目录下的 "
            "/Applications 文件夹后重新启动。\n"),
        wxDefaultPosition, wxDefaultSize, 0);
    move_bundle_description->Wrap(500);
    bSizer22->Add(move_bundle_description, 0, wxALL, 10);

    bSizer22->Add(0, 20, 1, wxEXPAND, 5);

    move_bundle_quit_button =
        new wxButton(move_bundle_panel, wxID_ANY, wxString::FromUTF8("退出"),
                     wxDefaultPosition, wxDefaultSize, 0);

    move_bundle_quit_button->SetDefault();
    bSizer22->Add(move_bundle_quit_button, 0, wxALIGN_RIGHT | wxALL, 10);

    move_bundle_panel->SetSizer(bSizer22);
    move_bundle_panel->Layout();
    bSizer22->Fit(move_bundle_panel);
    m_simplebook->AddPage(move_bundle_panel, wxT("a page"), false);
    legacy_version_panel =
        new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition, wxDefaultSize,
                    wxTAB_TRAVERSAL);
    legacy_version_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer21;
    bSizer21 = new wxBoxSizer(wxVERTICAL);

    legacy_version_title = new wxStaticText(
        legacy_version_panel, wxID_ANY,
        wxString::FromUTF8("检测到旧版本 Espanso"), wxDefaultPosition,
        wxDefaultSize, 0);
    legacy_version_title->Wrap(-1);
    legacy_version_title->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT,
                                         wxFONTSTYLE_NORMAL, wxFONTWEIGHT_BOLD,
                                         false, wxEmptyString));

    bSizer21->Add(legacy_version_title, 0,
                  wxALIGN_CENTER_HORIZONTAL | wxALIGN_LEFT | wxTOP, 20);

    bSizer21->Add(0, 20, 0, 0, 5);

    legacy_version_description = new wxStaticText(
        legacy_version_panel, wxID_ANY,
        wxString::FromUTF8(
            "检测到正在运行的旧版 Espanso 进程，这会阻止新版本正常工作。\n\n"
            "请先结束并卸载旧版 Espanso 后再继续。\n\n"
            "如果你已经卸载了旧版本，可能需要重启电脑才能检测到更改。\n\n"
            "更多信息请访问："),
        wxDefaultPosition, wxDefaultSize, 0);
    legacy_version_description->Wrap(500);
    bSizer21->Add(legacy_version_description, 0, wxLEFT | wxRIGHT | wxTOP, 10);

    legacy_version_docs_link = new wxHyperlinkCtrl(
        legacy_version_panel, wxID_ANY,
        wxT("https://espanso.org/legacy/uninstall"),
        wxT("https://espanso.org/legacy/uninstall"), wxDefaultPosition,
        wxDefaultSize, wxHL_DEFAULT_STYLE);
    bSizer21->Add(legacy_version_docs_link, 0, wxLEFT | wxRIGHT, 10);

    bSizer21->Add(0, 0, 1, wxEXPAND, 5);

    legacy_version_continue_button =
        new wxButton(legacy_version_panel, wxID_ANY, wxString::FromUTF8("继续"),
                     wxDefaultPosition, wxDefaultSize, 0);

    legacy_version_continue_button->SetDefault();
    legacy_version_continue_button->Enable(false);

    bSizer21->Add(legacy_version_continue_button, 0, wxALIGN_RIGHT | wxALL, 10);

    legacy_version_panel->SetSizer(bSizer21);
    legacy_version_panel->Layout();
    bSizer21->Fit(legacy_version_panel);
    m_simplebook->AddPage(legacy_version_panel, wxT("a page"), false);
    wrong_edition_panel = new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition,
                                      wxDefaultSize, wxTAB_TRAVERSAL);
    wrong_edition_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer213;
    bSizer213 = new wxBoxSizer(wxVERTICAL);

    wrong_edition_title = new wxStaticText(
        wrong_edition_panel, wxID_ANY, wxString::FromUTF8("检测到版本不兼容"),
        wxDefaultPosition, wxDefaultSize, 0);
    wrong_edition_title->Wrap(-1);
    wrong_edition_title->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT,
                                        wxFONTSTYLE_NORMAL, wxFONTWEIGHT_BOLD,
                                        false, wxEmptyString));

    bSizer213->Add(wrong_edition_title, 0,
                   wxALIGN_CENTER_HORIZONTAL | wxALIGN_LEFT | wxTOP, 20);

    bSizer213->Add(0, 20, 0, 0, 5);

    wrong_edition_description_x11 = new wxStaticText(
        wrong_edition_panel, wxID_ANY,
        wxString::FromUTF8(
            "当前版本的 Espanso 面向 X11 桌面环境编译，但你当前似乎正运行在 "
            "Wayland 桌面环境下。\n\n"
            "这两个版本互不兼容。如需使用 Espanso，请切换至 X11 桌面环境，"
            "或下载对应的 Wayland 版本。\n\n更多信息："),
        wxDefaultPosition, wxDefaultSize, 0);
    wrong_edition_description_x11->Wrap(500);
    bSizer213->Add(wrong_edition_description_x11, 0,
                   wxEXPAND | wxLEFT | wxRIGHT | wxTOP, 10);

    wrong_edition_description_wayland = new wxStaticText(
        wrong_edition_panel, wxID_ANY,
        wxString::FromUTF8(
            "当前版本的 Espanso 面向 Wayland 桌面环境编译，但你当前似乎正运行在 "
            "X11 桌面环境下。\n\n"
            "这两个版本互不兼容。如需使用 Espanso，请切换至 Wayland 桌面环境，"
            "或下载对应的 X11 版本。\n\n更多信息："),
        wxDefaultPosition, wxDefaultSize, 0);
    wrong_edition_description_wayland->Wrap(500);
    bSizer213->Add(wrong_edition_description_wayland, 0,
                   wxEXPAND | wxLEFT | wxTOP, 10);

    wrong_edition_link = new wxHyperlinkCtrl(
        wrong_edition_panel, wxID_ANY, wxT("https://espanso.org/install"),
        wxT("https://espanso.org/install"), wxDefaultPosition, wxDefaultSize,
        wxHL_DEFAULT_STYLE);
    bSizer213->Add(wrong_edition_link, 0, wxLEFT | wxRIGHT, 10);

    bSizer213->Add(0, 0, 1, wxEXPAND, 5);

    wrong_edition_button = new wxButton(wrong_edition_panel, wxID_ANY,
                                        wxString::FromUTF8("退出 Espanso"),
                                        wxDefaultPosition, wxDefaultSize, 0);

    wrong_edition_button->SetDefault();
    bSizer213->Add(wrong_edition_button, 0, wxALIGN_RIGHT | wxALL, 10);

    wrong_edition_panel->SetSizer(bSizer213);
    wrong_edition_panel->Layout();
    bSizer213->Fit(wrong_edition_panel);
    m_simplebook->AddPage(wrong_edition_panel, wxT("a page"), false);
    migrate_panel = new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition,
                                wxDefaultSize, wxTAB_TRAVERSAL);
    migrate_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer16;
    bSizer16 = new wxBoxSizer(wxVERTICAL);

    migrate_title = new wxStaticText(
        migrate_panel, wxID_ANY, wxString::FromUTF8("迁移配置文件"),
        wxDefaultPosition, wxDefaultSize, 0);
    migrate_title->Wrap(-1);
    migrate_title->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT, wxFONTSTYLE_NORMAL,
                                  wxFONTWEIGHT_BOLD, false, wxEmptyString));

    bSizer16->Add(migrate_title, 0,
                  wxALIGN_CENTER_HORIZONTAL | wxALIGN_LEFT | wxTOP, 20);

    m_scrolledWindow4 = new wxScrolledWindow(
        migrate_panel, wxID_ANY, wxDefaultPosition, wxDefaultSize, wxVSCROLL);
    m_scrolledWindow4->SetScrollRate(5, 5);
    wxBoxSizer *bSizer211;
    bSizer211 = new wxBoxSizer(wxVERTICAL);

    bSizer211->Add(0, 20, 0, 0, 5);

    migrate_description = new wxStaticText(
        m_scrolledWindow4, wxID_ANY,
        wxString::FromUTF8(
            "新版本采用了略有调整的配置格式，以支持更多全新功能。\n\n"
            "为便于平稳过渡，Espanso 提供以下两种选择：\n\n"
            "  - 自动将旧配置备份至“文档”文件夹，并迁移至新格式（推荐）。\n"
            "  - 使用兼容模式，不改动现有配置文件。\n\n"
            "请注意：\n\n"
            "  - 兼容模式不支持 Espanso 的全部新功能\n"
            "  - 你随时可以在以后手动迁移配置\n\n"
            "更多信息请访问："),
        wxDefaultPosition, wxDefaultSize, 0);
    migrate_description->Wrap(500);
    bSizer211->Add(migrate_description, 0, wxLEFT | wxRIGHT | wxTOP, 10);

    migrate_link = new wxHyperlinkCtrl(
        m_scrolledWindow4, wxID_ANY, wxT("https://espanso.org/migration"),
        wxT("https://espanso.org/migration"), wxDefaultPosition, wxDefaultSize,
        wxHL_DEFAULT_STYLE);
    bSizer211->Add(migrate_link, 0, wxLEFT | wxRIGHT, 10);

    m_scrolledWindow4->SetSizer(bSizer211);
    m_scrolledWindow4->Layout();
    bSizer211->Fit(m_scrolledWindow4);
    bSizer16->Add(m_scrolledWindow4, 1, wxEXPAND | wxALL, 5);

    wxBoxSizer *bSizer8;
    bSizer8 = new wxBoxSizer(wxHORIZONTAL);

    migrate_compatibility_mode_button = new wxButton(
        migrate_panel, wxID_ANY, wxString::FromUTF8("使用兼容模式"),
        wxDefaultPosition, wxDefaultSize, 0);
    bSizer8->Add(migrate_compatibility_mode_button, 0, wxALL, 10);

    bSizer8->Add(0, 0, 1, wxEXPAND, 5);

    migrate_backup_and_migrate_button =
        new wxButton(migrate_panel, wxID_ANY, wxString::FromUTF8("备份并迁移"),
                     wxDefaultPosition, wxDefaultSize, 0);

    migrate_backup_and_migrate_button->SetDefault();
    bSizer8->Add(migrate_backup_and_migrate_button, 0, wxALL, 10);

    bSizer16->Add(bSizer8, 0, wxEXPAND, 5);

    migrate_panel->SetSizer(bSizer16);
    migrate_panel->Layout();
    bSizer16->Fit(migrate_panel);
    m_simplebook->AddPage(migrate_panel, wxT("a page"), false);
    auto_start_panel = new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition,
                                   wxDefaultSize, wxTAB_TRAVERSAL);
    auto_start_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer18;
    bSizer18 = new wxBoxSizer(wxVERTICAL);

    m_scrolledWindow6 =
        new wxScrolledWindow(auto_start_panel, wxID_ANY, wxDefaultPosition,
                             wxDefaultSize, wxHSCROLL | wxVSCROLL);
    m_scrolledWindow6->SetScrollRate(5, 5);
    wxBoxSizer *bSizer2122;
    bSizer2122 = new wxBoxSizer(wxVERTICAL);

    auto_start_title = new wxStaticText(
        m_scrolledWindow6, wxID_ANY, wxString::FromUTF8("开机自动启动"),
        wxDefaultPosition, wxDefaultSize, 0);
    auto_start_title->Wrap(-1);
    auto_start_title->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT,
                                     wxFONTSTYLE_NORMAL, wxFONTWEIGHT_BOLD,
                                     false, wxEmptyString));

    bSizer2122->Add(auto_start_title, 0,
                    wxALIGN_CENTER_HORIZONTAL | wxALIGN_LEFT | wxTOP, 20);

    bSizer2122->Add(0, 20, 0, 0, 5);

    auto_start_description = new wxStaticText(
        m_scrolledWindow6, wxID_ANY,
        wxString::FromUTF8("Espanso 可以在电脑开机时自动启动。\n\n是否启用？"),
        wxDefaultPosition, wxDefaultSize, 0);
    auto_start_description->Wrap(500);
    bSizer2122->Add(auto_start_description, 0, wxLEFT | wxRIGHT | wxTOP, 10);

    auto_start_checkbox = new wxCheckBox(
        m_scrolledWindow6, wxID_ANY,
        wxString::FromUTF8("是，随系统自动启动 Espanso（推荐）"),
        wxDefaultPosition, wxDefaultSize, 0);
    auto_start_checkbox->SetValue(true);
    bSizer2122->Add(auto_start_checkbox, 0, wxALL, 20);

    auto_start_note = new wxStaticText(
        m_scrolledWindow6, wxID_ANY,
        wxString::FromUTF8("提示：你随时可以在之后关闭此选项。"),
        wxDefaultPosition, wxDefaultSize, 0);
    auto_start_note->Wrap(500);
    bSizer2122->Add(auto_start_note, 0, wxALL, 10);

    bSizer2122->Add(0, 0, 1, wxEXPAND, 5);

    m_scrolledWindow6->SetSizer(bSizer2122);
    m_scrolledWindow6->Layout();
    bSizer2122->Fit(m_scrolledWindow6);
    bSizer18->Add(m_scrolledWindow6, 1, wxEXPAND | wxALL, 5);

    auto_start_continue =
        new wxButton(auto_start_panel, wxID_ANY, wxString::FromUTF8("继续"),
                     wxDefaultPosition, wxDefaultSize, 0);

    auto_start_continue->SetDefault();
    bSizer18->Add(auto_start_continue, 0, wxALIGN_RIGHT | wxALL, 10);

    auto_start_panel->SetSizer(bSizer18);
    auto_start_panel->Layout();
    bSizer18->Fit(auto_start_panel);
    m_simplebook->AddPage(auto_start_panel, wxT("a page"), false);
    add_path_panel = new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition,
                                 wxDefaultSize, wxTAB_TRAVERSAL);
    add_path_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer20;
    bSizer20 = new wxBoxSizer(wxVERTICAL);

    m_scrolledWindow8 =
        new wxScrolledWindow(add_path_panel, wxID_ANY, wxDefaultPosition,
                             wxDefaultSize, wxHSCROLL | wxVSCROLL);
    m_scrolledWindow8->SetScrollRate(5, 5);
    wxBoxSizer *bSizer212;
    bSizer212 = new wxBoxSizer(wxVERTICAL);

    add_path_title = new wxStaticText(
        m_scrolledWindow8, wxID_ANY, wxString::FromUTF8("添加到 PATH 环境变量"),
        wxDefaultPosition, wxDefaultSize, 0);
    add_path_title->Wrap(-1);
    add_path_title->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT, wxFONTSTYLE_NORMAL,
                                   wxFONTWEIGHT_BOLD, false, wxEmptyString));

    bSizer212->Add(add_path_title, 0,
                   wxALIGN_CENTER_HORIZONTAL | wxALIGN_LEFT | wxTOP, 20);

    bSizer212->Add(0, 20, 0, 0, 5);

    add_path_description = new wxStaticText(
        m_scrolledWindow8, wxID_ANY,
        wxString::FromUTF8(
            "Espanso 提供丰富的命令行（CLI）工具，既能解锁更多高级功能，"
            "也便于排查配置问题。\n\n"
            "为了方便在终端中直接调用，可以自动将 espanso 添加到 PATH 环境变量。"
            "是否继续？\n"),
        wxDefaultPosition, wxDefaultSize, 0);
    add_path_description->Wrap(500);
    bSizer212->Add(add_path_description, 0, wxLEFT | wxRIGHT | wxTOP, 10);

    add_path_checkbox = new wxCheckBox(
        m_scrolledWindow8, wxID_ANY,
        wxString::FromUTF8("是，将 espanso 添加到 PATH"), wxDefaultPosition,
        wxDefaultSize, 0);
    add_path_checkbox->SetValue(true);
    bSizer212->Add(add_path_checkbox, 0, wxALL, 20);

    add_path_note = new wxStaticText(
        m_scrolledWindow8, wxID_ANY,
        wxString::FromUTF8(
            "提示：如果你不了解 PATH 环境变量是什么，建议保持勾选。"),
        wxDefaultPosition, wxDefaultSize, 0);
    add_path_note->Wrap(500);
    bSizer212->Add(add_path_note, 0, wxALL, 10);

    bSizer212->Add(0, 0, 1, wxEXPAND, 5);

    m_scrolledWindow8->SetSizer(bSizer212);
    m_scrolledWindow8->Layout();
    bSizer212->Fit(m_scrolledWindow8);
    bSizer20->Add(m_scrolledWindow8, 1, wxEXPAND | wxALL, 5);

    add_path_continue_button =
        new wxButton(add_path_panel, wxID_ANY, wxString::FromUTF8("继续"),
                     wxDefaultPosition, wxDefaultSize, 0);

    add_path_continue_button->SetDefault();
    bSizer20->Add(add_path_continue_button, 0, wxALIGN_RIGHT | wxALL, 10);

    add_path_panel->SetSizer(bSizer20);
    add_path_panel->Layout();
    bSizer20->Fit(add_path_panel);
    m_simplebook->AddPage(add_path_panel, wxT("a page"), false);
    accessibility_panel = new wxPanel(m_simplebook, wxID_ANY, wxDefaultPosition,
                                      wxDefaultSize, wxTAB_TRAVERSAL);
    accessibility_panel->SetBackgroundColour(
        wxSystemSettings::GetColour(wxSYS_COLOUR_WINDOW));

    wxBoxSizer *bSizer2121;
    bSizer2121 = new wxBoxSizer(wxVERTICAL);

    accessibility_title = new wxStaticText(
        accessibility_panel, wxID_ANY, wxString::FromUTF8("启用辅助功能权限"),
        wxDefaultPosition, wxDefaultSize, 0);
    accessibility_title->Wrap(-1);
    accessibility_title->SetFont(wxFont(18, wxFONTFAMILY_DEFAULT,
                                        wxFONTSTYLE_NORMAL, wxFONTWEIGHT_BOLD,
                                        false, wxEmptyString));

    bSizer2121->Add(accessibility_title, 0,
                    wxALIGN_CENTER_HORIZONTAL | wxALIGN_LEFT | wxTOP, 20);

    bSizer2121->Add(0, 20, 0, 0, 5);

    m_scrolledWindow1 =
        new wxScrolledWindow(accessibility_panel, wxID_ANY, wxDefaultPosition,
                             wxDefaultSize, wxVSCROLL);
    m_scrolledWindow1->SetScrollRate(5, 5);
    wxBoxSizer *bSizer81;
    bSizer81 = new wxBoxSizer(wxVERTICAL);

    accessibility_description = new wxStaticText(
        m_scrolledWindow1, wxID_ANY,
        wxString::FromUTF8(
            "Espanso 需要“辅助功能”权限才能检测输入并在应用中插入文本片段。\n\n"
            "请按以下步骤开启权限：\n\n"
            "1. 点击右下角的“启用”按钮\n"
            "2. 在弹出的对话框中，点击“打开系统设置（系统偏好设置）”\n"),
        wxDefaultPosition, wxDefaultSize, 0);
    accessibility_description->Wrap(500);
    bSizer81->Add(accessibility_description, 0, wxLEFT | wxRIGHT | wxTOP, 10);

    accessibility_image1 =
        new wxStaticBitmap(m_scrolledWindow1, wxID_ANY, wxNullBitmap,
                           wxDefaultPosition, wxDefaultSize, 0);
    bSizer81->Add(accessibility_image1, 0, wxALIGN_CENTER_HORIZONTAL | wxALL,
                  5);

    accessibility_description2 = new wxStaticText(
        m_scrolledWindow1, wxID_ANY,
        wxString::FromUTF8(
            "3. 然后在“隐私与安全性 → 辅助功能”面板中，点击左下角锁图标（1）"
            "解锁编辑，并勾选“Espanso”（2），如下图所示："),
        wxDefaultPosition, wxDefaultSize, 0);
    accessibility_description2->Wrap(500);
    bSizer81->Add(accessibility_description2, 0, wxALL, 10);

    accessibility_image2 =
        new wxStaticBitmap(m_scrolledWindow1, wxID_ANY, wxNullBitmap,
                           wxDefaultPosition, wxDefaultSize, 0);
    bSizer81->Add(accessibility_image2, 0, wxALIGN_CENTER_HORIZONTAL | wxALL,
                  5);

    m_scrolledWindow1->SetSizer(bSizer81);
    m_scrolledWindow1->Layout();
    bSizer81->Fit(m_scrolledWindow1);
    bSizer2121->Add(m_scrolledWindow1, 1, wxEXPAND | wxALL, 0);

    accessibility_enable_button =
        new wxButton(accessibility_panel, wxID_ANY, wxString::FromUTF8("启用"),
                     wxDefaultPosition, wxDefaultSize, 0);

    accessibility_enable_button->SetDefault();
    bSizer2121->Add(accessibility_enable_button, 0, wxALIGN_RIGHT | wxALL, 10);

    accessibility_panel->SetSizer(bSizer2121);
    accessibility_panel->Layout();
    bSizer2121->Fit(accessibility_panel);
    m_simplebook->AddPage(accessibility_panel, wxT("a page"), false);

    bSizer1->Add(m_simplebook, 1, wxEXPAND | wxALL, 5);

    this->SetSizer(bSizer1);
    this->Layout();

    this->Centre(wxBOTH);

    // Connect Events
    this->Connect(wxID_ANY, wxEVT_TIMER,
                  wxTimerEventHandler(WizardFrame::check_timer_tick));
    m_simplebook->Connect(wxEVT_COMMAND_BOOKCTRL_PAGE_CHANGED,
                          wxBookCtrlEventHandler(WizardFrame::on_page_changed),
                          NULL, this);
    welcome_start_button->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::welcome_start_clicked), NULL, this);
    move_bundle_quit_button->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::move_bundle_quit_clicked), NULL,
        this);
    wrong_edition_button->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::quit_espanso_clicked), NULL, this);
    migrate_compatibility_mode_button->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::migrate_compatibility_mode_clicked),
        NULL, this);
    migrate_backup_and_migrate_button->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::migrate_button_clicked), NULL, this);
    auto_start_continue->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::auto_start_continue_clicked), NULL,
        this);
    add_path_continue_button->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::add_path_continue_clicked), NULL,
        this);
    accessibility_enable_button->Connect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::accessibility_enable_clicked), NULL,
        this);
}

WizardFrame::~WizardFrame() {
    // Disconnect Events
    this->Disconnect(wxID_ANY, wxEVT_TIMER,
                     wxTimerEventHandler(WizardFrame::check_timer_tick));
    m_simplebook->Disconnect(
        wxEVT_COMMAND_BOOKCTRL_PAGE_CHANGED,
        wxBookCtrlEventHandler(WizardFrame::on_page_changed), NULL, this);
    welcome_start_button->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::welcome_start_clicked), NULL, this);
    move_bundle_quit_button->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::move_bundle_quit_clicked), NULL,
        this);
    wrong_edition_button->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::quit_espanso_clicked), NULL, this);
    migrate_compatibility_mode_button->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::migrate_compatibility_mode_clicked),
        NULL, this);
    migrate_backup_and_migrate_button->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::migrate_button_clicked), NULL, this);
    auto_start_continue->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::auto_start_continue_clicked), NULL,
        this);
    add_path_continue_button->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::add_path_continue_clicked), NULL,
        this);
    accessibility_enable_button->Disconnect(
        wxEVT_COMMAND_BUTTON_CLICKED,
        wxCommandEventHandler(WizardFrame::accessibility_enable_clicked), NULL,
        this);
}
