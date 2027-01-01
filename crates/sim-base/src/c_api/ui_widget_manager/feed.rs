//! Host feed operations mutate supplied state before synchronous consumer events.
use super::BulletTextListRecord;
use super::ButtonHeaderRecord;
use super::CaptureBarRecord;
use super::CaptureZoneRecord;
use super::DiscreteProgressStepsRecord;
use super::DoubleIconAndTextRecord;
use super::DoubleStateIconRowRecord;
use super::DoubleStatusBarRecord;
use super::FillUpFramesRecord;
use super::HorizontalCurrenciesRecord;
use super::IconAndTextRecord;
use super::IconTextAndBackgroundRecord;
use super::IconTextAndCurrenciesRecord;
use super::ItemDisplayRecord;
use super::MapPinAnimationRecord;
use super::PreyHuntProgressRecord;
use super::ScenarioHeaderCurrenciesRecord;
use super::ScenarioHeaderDelvesRecord;
use super::ScenarioHeaderTimerRecord;
use super::SpacerRecord;
use super::SpellDisplayRecord;
use super::StackedResourceTrackerRecord;
use super::StatusBarRecord;
use super::TextColumnRowVisualizationInfo;
use super::TextWithStateRecord;
use super::TextWithSubtextRecord;
use super::TextureAndTextRecord;
use super::TextureAndTextRowRecord;
use super::TextureWithAnimationRecord;
use super::TugOfWarRecord;
use super::UnitPowerBarRecord;
use super::ZoneControlRecord;

/// The variant names are the names of `Enum.UIWidgetVisualizationType`.
#[derive(Debug, Clone, serde::Deserialize)]
pub enum WidgetVisualization {
    IconAndText(IconAndTextRecord),
    IconTextAndBackground(IconTextAndBackgroundRecord),
    IconTextAndCurrencies(IconTextAndCurrenciesRecord),
    HorizontalCurrencies(HorizontalCurrenciesRecord),
    ItemDisplay(ItemDisplayRecord),
    CaptureBar(CaptureBarRecord),
    StatusBar(StatusBarRecord),
    DoubleStatusBar(DoubleStatusBarRecord),
    DoubleStateIconRow(DoubleStateIconRowRecord),
    ZoneControl(ZoneControlRecord),
    CaptureZone(CaptureZoneRecord),
    TextureWithAnimation(TextureWithAnimationRecord),
    UnitPowerBar(UnitPowerBarRecord),
    FillUpFrames(FillUpFramesRecord),
    MapPinAnimation(MapPinAnimationRecord),
    TugOfWar(TugOfWarRecord),
    TextureAndText(TextureAndTextRecord),
    TextureAndTextRow(TextureAndTextRowRecord),
    TextWithState(TextWithStateRecord),
    TextWithSubtext(TextWithSubtextRecord),
    DoubleIconAndText(DoubleIconAndTextRecord),
    BulletTextList(BulletTextListRecord),
    TextColumnRow(TextColumnRowVisualizationInfo),
    SpellDisplay(SpellDisplayRecord),
    Spacer(SpacerRecord),
    StackedResourceTracker(StackedResourceTrackerRecord),
    #[serde(rename = "ScenarioHeaderCurrenciesAndBackground")]
    ScenarioHeaderCurrencies(ScenarioHeaderCurrenciesRecord),
    ScenarioHeaderTimer(ScenarioHeaderTimerRecord),
    ScenarioHeaderDelves(ScenarioHeaderDelvesRecord),
    DiscreteProgressSteps(DiscreteProgressStepsRecord),
    ButtonHeader(ButtonHeaderRecord),
    PreyHuntProgress(PreyHuntProgressRecord),
}

impl WidgetVisualization {
    pub fn widget_type(&self) -> u32 {
        match self {
            Self::IconAndText(_) => 0,
            Self::IconTextAndBackground(_) => 4,
            Self::IconTextAndCurrencies(_) => 7,
            Self::HorizontalCurrencies(_) => 9,
            Self::ItemDisplay(_) => 27,
            Self::CaptureBar(_) => 1,
            Self::StatusBar(_) => 2,
            Self::DoubleStatusBar(_) => 3,
            Self::DoubleStateIconRow(_) => 14,
            Self::ZoneControl(_) => 16,
            Self::CaptureZone(_) => 17,
            Self::TextureWithAnimation(_) => 18,
            Self::UnitPowerBar(_) => 23,
            Self::FillUpFrames(_) => 24,
            Self::MapPinAnimation(_) => 26,
            Self::TugOfWar(_) => 28,
            remaining => remaining.remaining_widget_type(),
        }
    }

    fn remaining_widget_type(&self) -> u32 {
        match self {
            Self::TextureAndText(_) => 12,
            Self::TextureAndTextRow(_) => 15,
            Self::TextWithState(_) => 8,
            Self::TextWithSubtext(_) => 25,
            Self::DoubleIconAndText(_) => 5,
            Self::BulletTextList(_) => 10,
            Self::TextColumnRow(_) => 21,
            Self::SpellDisplay(_) => 13,
            Self::Spacer(_) => 22,
            Self::StackedResourceTracker(_) => 6,
            Self::ScenarioHeaderCurrencies(_) => 11,
            Self::ScenarioHeaderTimer(_) => 20,
            Self::ScenarioHeaderDelves(_) => 29,
            Self::DiscreteProgressSteps(_) => 19,
            Self::ButtonHeader(_) => 30,
            Self::PreyHuntProgress(_) => 31,
            _ => unreachable!("primary widget type already matched"),
        }
    }
}
