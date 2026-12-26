use serde::Serialize;
use twilight_model::channel::message::{Component, EmojiReactionType};

use super::{ComponentsV2, Limits, ModernComponent, text_display};
use crate::{
    Error, Result,
    ui::{Button, check_button, check_custom_id, exceeds_character_limit, is_absolute_http_url},
};

/// Overflow Menu に表示する選択項目です。
#[derive(Clone, Debug, Serialize)]
#[must_use]
pub struct MenuActionItem {
    #[serde(rename = "type")]
    kind: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    custom_id: Option<String>,
    label: String,
    style: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    emoji: Option<EmojiReactionType>,
    disabled: bool,
}

impl MenuActionItem {
    /// 選択時に指定のカスタム ID を送る項目です。
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            kind: 26,
            custom_id: Some(id.into()),
            label: label.into(),
            style: 1,
            url: None,
            description: None,
            emoji: None,
            disabled: false,
        }
    }

    /// 選択時に指定のカスタム ID を送る、強調表示の項目です。
    pub fn danger(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            style: 2,
            ..Self::new(id, label)
        }
    }

    /// 指定した URL を開きます。選択イベントは発生しません。
    pub fn link(label: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            style: 3,
            custom_id: None,
            url: Some(url.into()),
            ..Self::new("", label)
        }
    }

    /// ラベルの下に最大 100 文字の説明を表示します。
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// 項目の先頭に絵文字を表示します。
    pub fn emoji(mut self, emoji: EmojiReactionType) -> Self {
        self.emoji = Some(emoji);
        self
    }

    /// 項目を選択できない状態にします。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn check<'a>(&'a self, limits: &mut Limits<'a>) -> Result<()> {
        check_text(&self.label, 80)?;
        if let Some(description) = &self.description {
            check_text(description, 100)?;
        }
        if let Some(id) = &self.custom_id {
            check_custom_id(&mut limits.custom_ids, id)?;
        }
        if let Some(url) = &self.url
            && (exceeds_character_limit(url, 512) || !is_absolute_http_url(url))
        {
            return Err(Error::InvalidUi(
                "メニューのリンクには 512 文字以内の絶対 HTTP(S) URL が必要です。",
            ));
        }
        if matches!(&self.emoji, Some(EmojiReactionType::Unicode { name }) if name.trim().is_empty())
        {
            return Err(Error::InvalidUi("メニューの絵文字が空です。"));
        }
        limits.add_count(1)
    }
}

fn check_text(text: &str, limit: usize) -> Result<()> {
    if text.trim().is_empty() || exceeds_character_limit(text, limit) {
        return Err(Error::InvalidUi(
            "メニューのラベルまたは説明の長さが無効です。",
        ));
    }
    Ok(())
}

/// Overflow Menu 内の、見出しを付けられる項目のまとまりです。
#[derive(Clone, Debug, Serialize)]
#[must_use]
pub struct OverflowMenuGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    components: Vec<MenuActionItem>,
}

impl OverflowMenuGroup {
    /// 項目をまとめます。
    pub fn new(items: Vec<MenuActionItem>) -> Self {
        Self {
            label: None,
            components: items,
        }
    }

    /// グループの見出しを指定します。
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// 最大 8 項目をグループに分けて表示する Components V2 のメニューです。
#[derive(Clone, Debug, Serialize)]
#[must_use]
pub struct OverflowMenu {
    #[serde(rename = "type")]
    kind: u8,
    groups: Vec<OverflowMenuGroup>,
}

impl OverflowMenu {
    /// メニューのグループを指定します。
    pub fn new(groups: Vec<OverflowMenuGroup>) -> Self {
        Self { kind: 25, groups }
    }

    pub(super) fn check<'a>(&'a self, limits: &mut Limits<'a>) -> Result<()> {
        if !(1..=8).contains(&self.groups.len()) {
            return Err(Error::InvalidUi(
                "Overflow Menu にはグループを 1〜8 個指定してください。",
            ));
        }
        limits.add_count(1)?;
        let mut count = 0;
        for group in &self.groups {
            count += group.components.len();
            if group.components.is_empty() || count > 8 {
                return Err(Error::InvalidUi(
                    "Overflow Menu の各グループには項目が必要です。メニュー全体で最大 8 項目です。",
                ));
            }
            if let Some(label) = &group.label {
                check_text(label, 80)?;
            }
            for item in &group.components {
                item.check(limits)?;
            }
        }
        Ok(())
    }
}

/// ボタンと Overflow Menu を混在させる行の部品です。
#[derive(Clone, Debug)]
pub enum OverflowRowItem {
    /// 通常のボタンです。
    Button(Button),
    /// Overflow Menu です。
    Menu(OverflowMenu),
}

impl From<Button> for OverflowRowItem {
    fn from(button: Button) -> Self {
        Self::Button(button)
    }
}

impl From<OverflowMenu> for OverflowRowItem {
    fn from(menu: OverflowMenu) -> Self {
        Self::Menu(menu)
    }
}

impl OverflowRowItem {
    pub(super) fn wire(&self) -> Result<serde_json::Value> {
        match self {
            Self::Button(button) => serde_json::to_value(Component::Button(button.0.clone())),
            Self::Menu(menu) => serde_json::to_value(menu),
        }
        .map_err(Error::handler)
    }

    pub(super) fn check<'a>(&'a self, limits: &mut Limits<'a>) -> Result<()> {
        match self {
            Self::Button(button) => {
                limits.add_count(1)?;
                limits.add_id(button.0.id)?;
                check_button(&button.0, &mut limits.custom_ids)
            }
            Self::Menu(menu) => menu.check(limits),
        }
    }
}

impl ComponentsV2 {
    /// Overflow Menu を行に置きます。
    pub fn overflow_menu(self, menu: OverflowMenu) -> Self {
        self.overflow_row(vec![menu.into()])
    }

    /// 最大 5 個のボタンと Overflow Menu を同じ行に置きます。
    pub fn overflow_row(self, items: Vec<OverflowRowItem>) -> Self {
        self.push_modern(ModernComponent::OverflowRow(items))
    }

    /// セクションの横に Overflow Menu を置きます。
    pub fn section_with_overflow_menu(
        self,
        text: impl IntoIterator<Item = impl Into<String>>,
        menu: OverflowMenu,
    ) -> Self {
        let text = text.into_iter().map(text_display).collect();
        self.push_modern(ModernComponent::OverflowSection { text, menu })
    }
}

#[cfg(test)]
#[test]
fn validates_overflow_count_and_duplicate_ids() -> Result<()> {
    let menu = OverflowMenu::new(vec![OverflowMenuGroup::new(vec![MenuActionItem::new(
        "action", "Run",
    )])]);
    let message = ComponentsV2::new().overflow_menu(menu.clone());
    message.validate()?;
    let wire = serde_json::to_value(message.wire_components()?).map_err(Error::handler)?;
    assert_eq!(
        wire[0]["components"][0]["groups"][0]["components"][0]["type"],
        26
    );
    assert!(message.overflow_menu(menu).validate().is_err());
    let items = (0..9)
        .map(|i| MenuActionItem::new(i.to_string(), "item"))
        .collect();
    assert!(
        ComponentsV2::new()
            .overflow_menu(OverflowMenu::new(vec![OverflowMenuGroup::new(items)]))
            .validate()
            .is_err()
    );
    Ok(())
}
