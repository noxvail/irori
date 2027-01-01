use gpui_kit::SharedString;
use gpui_kit::component::select::SelectItem;
use irori_reshade::renodx::RenodxMod;

#[derive(Clone)]
pub(super) struct ChoiceItem {
    id: SharedString,
    label: SharedString,
    search: SharedString,
}

impl From<&RenodxMod> for ChoiceItem {
    fn from(item: &RenodxMod) -> Self {
        Self {
            id: item.id.clone().into(),
            label: item.label().into(),
            search: item.install_label().to_lowercase().into(),
        }
    }
}

impl SelectItem for ChoiceItem {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &SharedString {
        &self.id
    }

    fn matches(&self, query: &str) -> bool {
        self.search.contains(&query.to_lowercase())
    }
}
