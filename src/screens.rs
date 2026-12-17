use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Phase {
    #[default]
    Start,
    Hud,
    End,
}
impl Phase {
    pub const ALL: [Phase; 3] = [Self::Start, Self::Hud, Self::End];
    pub fn label(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::Hud => "HUD",
            Self::End => "End",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Element {
    Text,
    Panel,
    Button,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Click {
    #[default]
    Default,
    Restart,
    Title,
    Script,
}

impl Click {
    pub fn label(self, phase: Phase) -> &'static str {
        match self {
            Self::Default => match phase {
                Phase::Start => "Start game",
                Phase::Hud => "Finish level",
                Phase::End => "Play again",
            },
            Self::Restart => "Restart game",
            Self::Title => "Return to start",
            Self::Script => "Send to Lua",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub kind: Element,
    #[serde(default)]
    pub click: Click,
    pub text: String,
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub font: f32,
    pub ink: [u8; 3],
    pub fill: [u8; 3],
    pub opacity: u8,
    /// Hidden layers are kept but not drawn, in the editor's preview or in the game.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl Layer {
    pub fn new(kind: Element, phase: Phase) -> Self {
        let mut layer = Self {
            kind,
            click: Click::Default,
            text: "New text".into(),
            center: [50., 50.],
            size: [50., 12.],
            font: 36.,
            ink: [255, 255, 255],
            fill: [18, 21, 30],
            opacity: 215,
            hidden: false,
        };
        match kind {
            Element::Text => {}
            Element::Button => {
                layer.text = match phase {
                    Phase::Start => "Start game",
                    Phase::End => "Play again",
                    Phase::Hud => "Finish",
                }
                .into();
                layer.size = [24., 10.];
                layer.font = 24.;
                layer.ink = [18, 21, 30];
                layer.fill = [255, 217, 145];
                layer.opacity = 255;
            }
            Element::Panel => {
                layer.text.clear();
                layer.size = [42., 40.];
            }
        }
        layer
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Screen {
    pub enabled: bool,
    pub dim: u8,
    pub layers: Vec<Layer>,
}
impl Screen {
    pub fn template(phase: Phase) -> Self {
        let text = |value: &str, y, font| Layer {
            text: value.into(),
            center: [50., y],
            size: [88., 14.],
            font,
            ..Layer::new(Element::Text, phase)
        };
        let mut layers = vec![];
        if phase == Phase::Hud {
            layers.push(Layer {
                center: [12., 9.],
                size: [20., 10.],
                ..Layer::new(Element::Panel, phase)
            });
            layers.push(Layer {
                center: [12., 9.],
                size: [20., 10.],
                ..text("{score} / {total}", 9., 26.)
            });
            layers.push(text("{message}", 90., 22.));
        } else {
            let start = phase == Phase::Start;
            layers.push(text(
                if start { "{level}" } else { "Level complete" },
                38.,
                62.,
            ));
            layers.push(Layer {
                ink: [255, 224, 166],
                ..text(
                    if start {
                        "Collect all the sparks"
                    } else {
                        "{score} / {total} sparks"
                    },
                    50.,
                    24.,
                )
            });
            layers.push(Layer {
                center: [50., 65.],
                ..Layer::new(Element::Button, phase)
            });
        }
        Self {
            enabled: false,
            dim: if phase == Phase::Hud { 0 } else { 145 },
            layers,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Screens(pub [Screen; 3]);

impl Default for Screens {
    fn default() -> Self {
        Self(Phase::ALL.map(Screen::template))
    }
}
impl Screens {
    pub fn validate(&self) -> Result<(), String> {
        for phase in Phase::ALL {
            let s = &self.0[phase as usize];
            if s.layers.len() > 64
                || s.layers.iter().any(|l| {
                    (l.click == Click::Script && phase != Phase::Hud)
                        || l.text.chars().count() > 256
                        || !(10. ..=120.).contains(&l.font)
                        || l.size.iter().any(|n| !(3. ..=100.).contains(n))
                        || l.center.iter().any(|n| !(0. ..=100.).contains(n))
                })
            {
                return Err(format!("Invalid layer in {} screen", phase.label()));
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct Designer {
    pub open: bool,
    pub phase: Phase,
    pub selected: usize,
}
