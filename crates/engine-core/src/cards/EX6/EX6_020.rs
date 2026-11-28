//! EX6-020 Gatomon（テイルモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Champion / Vaccine / [Holy Beast].
//! Digivolve: Yellow/Purple Lv.3: Cost 2 (§4-24 two single-colour OR lines — Yellow Lv.3 cost 2 /
//!   Purple Lv.3 cost 2).
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the [Angel],
//!     [Archangel] or [Fallen Angel] trait and 1 [Mirei Mikagura] among them to the hand. Return the
//!     rest to the bottom of the deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q3717 — even if only one category is revealed, you still add that one. Q3718 — if BOTH a
//!   qualifying [Angel]/[Archangel]/[Fallen Angel] card and a [Mirei Mikagura] are revealed, you MUST
//!   add both (add as many cards as possible — you can't decline an available add).
//!
//! - inherited `[When Attacking][OPT]` = a MANDATORY 1-target -2000 DP for the turn (empty opponent
//!   board = no-op). Printed [Once Per Turn].

use crate::card_query::catalog::ex6_020 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_020::GROUP_ANGEL_FAMILY;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_020::GROUP_MIREI_MIKAGURA;

use crate::decision::prompt::catalog::ex6_020::ADD_ANGEL;
use crate::decision::prompt::catalog::ex6_020::ADD_MIREI;
use crate::decision::prompt::catalog::ex6_020::DEBUFF_TARGET;

/// A revealed card is a category-1 target: effective traits contain [Angel]/[Archangel]/[Fallen
/// Angel].
fn is_angel_family(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_ANGEL)
        || r.matches_trait(&query::TRAIT_EXACT_ARCHANGEL)
        || r.matches_trait(&query::TRAIT_EXACT_FALLEN_ANGEL)
}

/// A revealed card is a category-2 target: the named card [Mirei Mikagura] (alias-aware).
fn is_mirei(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_EXACT_4)
}

/// Shared `[On Play]`/`[When Digivolving]` body: reveal top 3, add 1 Angel-family card and 1
/// [Mirei Mikagura] (each mandatory when present, one physical card counted once), rest to deck
/// bottom.
fn reveal_add(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // ONE window: the Angel-family add and the [Mirei Mikagura] add are roles over
            // the same reveal — "one physical card counted once" is the window's unconditional
            // cross-role exclusion.
            let angel_offsets = revealed_offsets_where(&revealed, is_angel_family);
            let mirei_offsets = revealed_offsets_where(&revealed, is_mirei);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_ANGEL.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ANGEL_FAMILY.clone()),
                            eligible: angel_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_MIREI.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_MIREI_MIKAGURA.clone()),
                            eligible: mirei_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[When Attacking][OPT]`: 1 of the opponent's Digimon gets -2000 DP for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX6-020",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the [Angel], [Archangel] or [Fallen Angel] trait and 1 [Mirei Mikagura] among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「天使型」/「大天使型」/「堕天使型」を持つカードと「御神楽ミレイ」1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中擁有「天使型」/「大天使型」/「墮天使型」特徵的卡片和「御神樂米蕾」各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“天使型”/“大天使型”/“堕天使型”特征的卡牌和1张“御神乐美丽”加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FALLEN: CardDef = CardDef {
        number: "T-FALLEN",
        name: "Fallenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static MIREI: CardDef = CardDef {
        number: "T-MIREI",
        name: "御神楽ミレイ",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // Q3718: [On Play] with BOTH categories present → add BOTH; rest to deck bottom.
    #[test]
    fn on_play_adds_both_categories() {
        let reg = Registry::new(vec![&CARD, &FALLEN, &MIREI, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-020".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),  // bottom filler
            "T-PLAIN".into(),  // revealed offset 2
            "T-MIREI".into(),  // revealed offset 1
            "T-FALLEN".into(), // revealed offset 0 (top)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FALLEN".to_string()),
            "added the Angel-family card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MIREI".to_string()),
            "added [Mirei Mikagura]"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string()),
            "the plain card was not added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-PLAIN"),
            "rest to deck bottom"
        );
    }

    // effect[1] `[When Digivolving]`: the same reveal-add body off the DIGIVOLVE entry (both tests
    // above enter through `[On Play]`). Gatomon digivolves onto a Yellow Lv.3 for 2.
    #[test]
    fn when_digivolving_adds_both_categories() {
        static YELLOW3: CardDef = CardDef {
            number: "T-Y3",
            name: "Yellow3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FALLEN, &MIREI, &PLAIN, &YELLOW3]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-Y3"])); // the Yellow Lv.3 digivolve source
        g.players[0].hand = vec!["EX6-020".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),  // bottom filler
            "T-PLAIN".into(),  // revealed offset 2
            "T-MIREI".into(),  // revealed offset 1
            "T-FALLEN".into(), // revealed offset 0 (top once the §8-1-3 card is drawn)
            "T-PLAIN".into(),  // the §8-1-3 digivolve draw
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-Y3".to_string(), "EX6-020".to_string()]),
            "Gatomon digivolved onto the Yellow Lv.3"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FALLEN".to_string()),
            "added the Angel-family card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MIREI".to_string()),
            "added [Mirei Mikagura]"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-PLAIN"),
            "rest to deck bottom"
        );
        assert_eq!(c.memory, 5 - 2, "the Yellow Lv.3 digivolve line cost 2");
    }

    // Q3717: only [Mirei Mikagura] present → add just that one.
    #[test]
    fn adds_only_mirei_when_no_angel() {
        let reg = Registry::new(vec![&CARD, &MIREI, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-020".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-MIREI".into(), // top
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MIREI".to_string()),
            "added [Mirei Mikagura]"
        );
    }

    // Inherited [When Attacking][OPT]: buried under a host that attacks → 1 opponent Digimon -2000.
    #[test]
    fn inherited_debuffs_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FOE]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["EX6-020", "T-PLAIN"])); // Gatomon buried
        let mut foe = inst(9, &["T-FOE"]);
        foe.suspended = true; // §11-2-7-1: only a suspended opponent Digimon is a legal attack target
        g.players[1].battle.push(foe);
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![9]));
        }
        let c = e.committed();
        if let Some(f) = c.players[1].battle.iter().find(|i| i.iid == 9) {
            assert_eq!(
                crate::effective_dp(c, &reg, f.iid),
                3000,
                "opponent Digimon got -2000 DP for the turn"
            );
        }
    }
}
