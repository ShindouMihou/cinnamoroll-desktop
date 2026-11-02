use super::world::Kind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Favorites {
    pub enabled: bool,
    scores: [u8; 10],
}

impl Default for Favorites {
    fn default() -> Self {
        Self {
            enabled: true,
            scores: [0; 10],
        }
    }
}

impl Favorites {
    pub const ITEMS: [Kind; 10] = [
        Kind::Ball,
        Kind::Brush,
        Kind::Dandelion,
        Kind::SnowGlobe,
        Kind::Treat,
        Kind::Wand,
        Kind::Ribbon,
        Kind::Tea,
        Kind::Plush,
        Kind::Blanket,
    ];

    pub fn valid(&self) -> bool {
        self.scores.iter().all(|score| *score <= 12)
    }

    pub fn remember(&mut self, kind: Kind) -> bool {
        if !self.enabled {
            return false;
        }
        let Some(index) = Self::ITEMS.iter().position(|item| *item == kind) else {
            return false;
        };
        if self.scores.iter().map(|n| u32::from(*n)).sum::<u32>() >= 60 {
            for score in &mut self.scores {
                *score /= 2;
            }
        }
        self.scores[index] = self.scores[index].saturating_add(1).min(12);
        true
    }

    pub fn choose(&self, last: Option<Kind>) -> Kind {
        let weights: [u32; 10] = std::array::from_fn(|index| {
            if Some(Self::ITEMS[index]) == last {
                0
            } else {
                4 + if self.enabled {
                    u32::from(self.scores[index].min(8))
                } else {
                    0
                }
            }
        });
        let mut pick = fastrand::u32(..weights.iter().sum::<u32>());
        for (kind, weight) in Self::ITEMS.into_iter().zip(weights) {
            if pick < weight {
                return kind;
            }
            pick -= weight;
        }
        Kind::Ball
    }

    pub fn has_preferences(&self) -> bool {
        self.scores.iter().any(|score| *score != 0)
    }
    pub fn reset(&mut self) {
        self.scores = [0; 10];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choices_remain_bounded_varied_local_and_resettable() {
        let mut favorites = Favorites::default();
        for _ in 0..1000 {
            favorites.remember(Kind::Ball);
        }
        assert!(favorites.valid());
        for _ in 0..100 {
            assert_ne!(favorites.choose(Some(Kind::Ball)), Kind::Ball);
        }
        let encoded = serde_json::to_string(&favorites).unwrap();
        assert_eq!(
            serde_json::from_str::<Favorites>(&encoded).unwrap(),
            favorites
        );
        favorites.enabled = false;
        let before = favorites.clone();
        assert!(!favorites.remember(Kind::Brush));
        assert_eq!(favorites, before);
        favorites.reset();
        assert_eq!(favorites.scores, [0; 10]);
        assert!(serde_json::from_str::<Favorites>("{}").unwrap().enabled);
    }
}
