//! BT21-057 Greymon（グレイモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Champion / Vaccine / [Dinosaur]·
//!   [ADVENTURE].
//! Digivolve: Black Lv.3: Cost 2. PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon]
//!   in name or w/[ADVENTURE] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] If you have [Tai Kamiya] or a Tamer with the [ADVENTURE] trait, give
//!     1 of your opponent's Digimon "[Start of Your Main Phase] This Digimon attacks." until their
//!     turn ends.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)
//!
//! Q&A references: Q4561.

use crate::card_query::catalog::bt21_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_057::GRANT_PICK;

/// "you have [Tai Kamiya] or a Tamer with the [ADVENTURE] trait" — the controller's battle-area Tamers.
fn has_tai_or_adventure_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_tamer()
                && (d.matches_name(&query::NAME_EXACT_1)
                    || crate::card_query::catalog::bt21_057::TRAIT_EXACT_1.matches(&d))
        })
    })
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    if !has_tai_or_adventure_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    // Mandatory "give 1 of your opponent's Digimon …" (forced pick when one exists).
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![iid],
                source: "BT21-057".to_string(),
                effect_idx: 2, // the granted "This Digimon attacks" body below
                expires: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// Granted `[Start of Your Main Phase]` body: the host attacks (re-enters real §11-2 via ForceAttack).
fn granted_attacks(ctx: &Ctx) -> RunResult {
    Ok(match ctx.self_iid.clone() {
        Some(host) => Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }]),
        None => Outcome::Nothing,
    })
}
pub static CARD: CardDef = CardDef {
    number: "BT21-057",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Agumon] in name: Cost 2.
        DigivolveReq {
            level: Some(3),
            name: Some("アグモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[ADVENTURE] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["アドベンチャー"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If you have [Tai Kamiya] or a Tamer with the [ADVENTURE] trait, give 1 of your opponent's Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【登場時】【進化時】自分の「八神太一」か特徴に「アドベンチャー」を持つ自分のテイマーがいるなら、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】若場上存在我方的「八神太一」或我方擁有「大冒險」特徵的馴獸師，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】若我方场上存在“八神太一”或拥有“大冒险”特征的驯兽师，则直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON3: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("アグモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アドベンチャー"] && r.cost == 2)
        );
    }

    // [On Play] with a [Tai Kamiya] Tamer: grant the forced-attack body to an opponent Digimon.
    #[test]
    fn on_play_grants_force_attack_with_tai() {
        let reg = Registry::new(vec![&CARD, &AGUMON3, &TAI, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-057".into()];
        g.players[0].battle.push(inst(1, &["T-TAI"])); // [Tai Kamiya] Tamer → condition met
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "BT21-057" && i.effect_idx == 2),
            "the forced-attack body is installed on the opponent Digimon"
        );
    }

    // [When Digivolving] with a [Tai Kamiya] Tamer: grant the forced-attack body (separate effect
    // slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_grants_force_attack_with_tai() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &TAI, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].battle.push(inst(2, &["T-TAI"])); // [Tai Kamiya] Tamer → condition met
        g.players[0].hand = vec!["BT21-057".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "BT21-057" && i.effect_idx == 2),
            "the forced-attack body is installed on the opponent Digimon (on digivolve)"
        );
    }

    // effect[2] `ActiveAt::Granted` `[Start of Your Main Phase]`: the granted body forces the host to
    // attack (BT12-107 idiom driven directly via `Instance::installed`).
    #[test]
    fn granted_forces_attack_on_recipients_main() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advance lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 3;
        let mut atk = inst(1, &["T-FOE"]);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT21-057".to_string(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(atk);
        // p0 (the user) has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "attacker suspended"
        );
    }

    // Without a [Tai Kamiya]/[ADVENTURE]-Tamer, the box does nothing.
    #[test]
    fn on_play_no_tamer_no_grant() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-057".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .installed()
                .iter()
                .any(|i| i.source == "BT21-057"),
            "no grant without the Tamer condition"
        );
    }

    // inherited ＜Reboot＞ when buried.
    #[test]
    fn inherited_reboot_when_buried() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-057", "T-FOE"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inherited ＜Reboot＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
