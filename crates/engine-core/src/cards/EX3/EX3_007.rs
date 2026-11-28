//! EX3-007 Lavorvomon（ラヴォーボモン） — Digimon / Red / Lv.4 / DP 4000 / play 4 / Champion / Virus / [Rock Dragon].
//! Digivolve: Red/Black Lv.3: Cost 2 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Rock Dragon], [Earth
//!     Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits and 1 [Hina Kurihara]
//!     among them to your hand. Place the rest at the bottom of your deck in any order.
//! [Inherited]
//!   [When Attacking] If this Digimon has an [On Play] effect, delete 1 of your opponent's Digimon
//!     with 3000 DP or less.
//! [Security] (none)
//! Q&A: Q3372 — if only ONE of the two kinds is among the revealed, you may still add that one.
//!   Q3373 — if BOTH are revealed, you MUST add as many as possible (you can't skip one).
//!
//! - digivolve: the printed Red/Black Lv.3 line = §4-24 colour OR → two single-colour lines.
//!
//! - effect[0] `[On Play]` reveal-add (BT3-093 two-group idiom): reveal top 4, add 1 trait-Digimon
//!   (one of the 5 named traits) AND 1 [Hina Kurihara] (name-exact). The two groups can't overlap (a
//!   trait Digimon vs a Tamer), so two sequential mandatory single-group picks; each add is mandatory
//!   when a candidate exists (Q3372/Q3373). Rest → deck bottom via the owned reveal batch.

use crate::card_query::catalog::ex3_007 as query;
use crate::cards::card_ex3_005::inherited_when_attacking;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_007::GROUP_DRAGON_TRAIT_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_007::GROUP_HINA_KURIHARA;

use crate::decision::prompt::catalog::ex3_007::ADD_HINA_PROMPT;
use crate::decision::prompt::catalog::ex3_007::ADD_TRAIT_PROMPT;

/// A Digimon with one of the 5 named "Dragon-part" traits — the Hina Kurihara deck search filter
/// (also EX3-048 Jazardmon). Exact-trait match (alias-aware effective traits).
fn hina_search_trait(r: &RevealedCard) -> bool {
    const TRAITS: &[&crate::TraitRef] = &[
        &crate::card_query::catalog::ex3_007::TRAIT_EXACT_1,
        &crate::card_query::catalog::ex3_007::TRAIT_EXACT_2,
        &crate::card_query::catalog::ex3_007::TRAIT_EXACT_3,
        &crate::card_query::catalog::ex3_007::TRAIT_EXACT_4,
        &crate::card_query::catalog::ex3_007::TRAIT_EXACT_5,
    ];
    r.is_digimon_card() && TRAITS.iter().any(|query| query.matches(&r))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the trait-Digimon add and the [Hina Kurihara] add are roles over the
            // same reveal — "the same card is never counted twice" is the window's unconditional
            // cross-role exclusion.
            let trait_offsets = revealed_offsets_where(&revealed, hina_search_trait);
            let hina_offsets =
                revealed_offsets_where(&revealed, |r| r.matches_name(&query::NAME_EXACT_1));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_TRAIT_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_DRAGON_TRAIT_DIGIMON.clone()),
                            eligible: trait_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_HINA_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_HINA_KURIHARA.clone()),
                            eligible: hina_offsets,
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

pub static CARD: CardDef = CardDef {
    number: "EX3-007",
    name: "ラヴォーボモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ROCK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Rock Dragon], [Earth Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits and 1 [Hina Kurihara] among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「岩竜型」か「地竜型」か「鳥竜型」か「機竜型」か「天竜型」を持つデジモンカードと「栗原ヒナ」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中擁有「岩龍型」或「地龍型」或「鳥龍型」或「機龍型」或「天龍型」特徵的數碼寶貝卡和「栗原陽菜」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“岩龙型”或“地龙型”或“鸟龙型”或“机龙型”或“天龙型”特征的数码宝贝卡牌和1张“栗原阳菜”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon has an [On Play] effect, delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】このデジモンが【登場時】効果を持つとき、DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】此數碼寶貝持有【登場時】效果時，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】当此数码宝贝拥有【登场时】效果时，消灭对方1只DP不高于3000的数码宝贝。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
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

    static ROCK_DRAGON: CardDef = CardDef {
        number: "T-RD",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK_DRAGON],
        ..CardDef::EMPTY
    };
    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A host WITH an [On Play] effect (for the inherited [When Attacking]).
    static ONPLAY_HOST: CardDef = CardDef {
        number: "T-OPH",
        name: "OnPlayHost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Oppsmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 with a trait-Digimon + a Hina + a filler → both added, filler to deck bottom.
    #[test]
    fn on_play_adds_trait_digimon_and_hina() {
        let reg = Registry::new(vec![&CARD, &ROCK_DRAGON, &HINA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-007".into()];
        // tail = top: revealed = ROCK(o0), HINA(o1), PLAIN(o2). (deck has only 3 → look = 3)
        g.players[0].deck = vec!["T-PL".into(), "T-HINA".into(), "T-RD".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RD".to_string()),
            "the trait Digimon was added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HINA".to_string()),
            "Hina Kurihara was added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-PL".to_string()),
            "the filler went to the deck bottom"
        );
    }

    // Q3372: only a Hina is revealed (no trait Digimon) → the Hina is still added.
    #[test]
    fn on_play_adds_hina_only_when_no_trait_digimon() {
        let reg = Registry::new(vec![&CARD, &HINA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-007".into()];
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-HINA".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HINA".to_string()),
            "the lone Hina was added (Q3372)"
        );
    }

    // Inherited [When Attacking] (shared with EX3-005): a host with an [On Play] effect deletes ≤3000.
    #[test]
    fn inherited_deletes_when_host_has_on_play() {
        let reg = Registry::new(vec![&CARD, &ONPLAY_HOST, &OPP_SMALL, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-007", "T-OPH"]));
        g.players[1].battle.push(inst(10, &["T-OS"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the shared inherited delete fired (host has an [On Play] effect)"
        );
    }
}
