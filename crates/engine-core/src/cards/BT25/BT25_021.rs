//! BT25-021 Gaomon（ガオモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Beast]/[DATA SQUAD].
//! Digivolve: Blue Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] [Wanyamon]/Lv.2 w/[DATA SQUAD] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Thomas H. Norstein] or card with the
//!     [DATA SQUAD] trait and 1 card with [Gaogamon] in its name among them to the hand. Return
//!     the rest to the bottom of the deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Both players ＜Draw 1＞.
//! [Security] (none)
//! Q&A: (no official Q&A for this card.)
//!
//! References: §2-3-1-2, §2-3-1-3.

use crate::card_query::catalog::bt25_021 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_021::GROUP_THOMAS_OR_SQUAD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_021::GROUP_GAOGAMON;

use crate::decision::prompt::catalog::bt25_021::ADD_GAOGAMON;
use crate::decision::prompt::catalog::bt25_021::ADD_THOMAS_OR_SQUAD;

/// Group A predicate: [Thomas H. Norstein] (exact, alias-aware) OR the [DATA SQUAD] trait.
fn thomas_or_data_squad(d: &impl CardTraits) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
        || data_squad(d, &crate::card_query::catalog::bt25_021::TRAIT_EXACT_1)
}

/// `[On Play]`: reveal 3 — add 1 group-A card and 1 [Gaogamon]-named card, rest to the bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A "1 [Thomas H. Norstein] or card with the [DATA SQUAD]
            // trait", group B "1 card with [Gaogamon] in its name" — "one physical card can't fill both
            // slots" is the window's unconditional cross-role exclusion.
            let a_offsets = offsets_where(thomas_or_data_squad);
            let b_offsets = offsets_where(|d| d.matches_name(&query::NAME_CONTAINS_GAOGAMON));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_THOMAS_OR_SQUAD.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_THOMAS_OR_SQUAD.clone()),
                            eligible: joint_first_role_cands(&a_offsets, &b_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_GAOGAMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GAOGAMON.clone()),
                            eligible: b_offsets,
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
    number: "BT25-021",
    name: "ガオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "[Wanyamon]/Lv.2 w/[DATA SQUAD]" = two OR lines.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ワニャモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["セイバーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Both players ＜Draw 1＞.",
                "【アタック時】[ターン1回]お互いは≪1ドロー≫。",
                "【攻擊時】［每回合1次］雙方《1抽》。",
                "【攻击时】[每回合1次]双方《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Thomas H. Norstein] or card with the [DATA SQUAD] trait and 1 card with [Gaogamon] in its name among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「トーマ・H・ノルシュタイン」か特徴「セイバーズ」を持つカード1枚と名称に「ガオガモン」を含むカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張「托馬・H・諾史丁」或擁有「拯救隊」特徵的卡片和1張名稱包含「迦奧迦獸」的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“托马・H・诺尔修坦”或拥有“拯救队”特征的卡牌和1张名称中包含“加奥加兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        // Inherited [When Attacking][OPT]: both players draw 1 (mandatory, no decision).
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let Event::Attacking { iid, .. } = ctx.event.clone() else {
                        return Ok(Outcome::Nothing);
                    };
                    if ctx.self_iid.clone() != Some(iid) {
                        return Ok(Outcome::Nothing); // the carrier is the attacker
                    }
                    Ok(Outcome::Sequence(vec![
                        Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                        Op::Draw {
                            player: 1 - ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static THOMAS: CardDef = CardDef {
        number: "T-THOMAS",
        name: "トーマ・H・ノルシュタイン",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [DATA SQUAD]-trait Digimon that is NOT Thomas (the group-A trait half).
    static SQUAD: CardDef = CardDef {
        number: "T-SQD",
        name: "Squadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // "MachGaogamon" name-CONTAINS "Gaogamon" (the §2-3-1-3 point of the filter).
    static MACHGAOGA: CardDef = CardDef {
        number: "T-MGG",
        name: "マッハガオガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play]: reveal 3 — the [Thomas H. Norstein] (group A, name-exact) + the MachGaogamon
    // (group B, name-contains) to hand; the filler to the bottom.
    #[test]
    fn on_play_adds_thomas_and_gaogamon_named() {
        let reg = Registry::new(vec![&CARD, &THOMAS, &MACHGAOGA, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-021".into()];
        // deck tail = top: reveal window (top→down) = THOMAS, MGG, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-MGG".into(), "T-THOMAS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-THOMAS"),
            "added the Tamer (group A)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MGG"),
            "added the [Gaogamon]-named card (name-contains, group B)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the lone non-match went to the bottom"
        );
    }

    // Group A also matches a plain [DATA SQUAD]-trait card (the predicate OR's trait half).
    #[test]
    fn group_a_matches_data_squad_trait() {
        let reg = Registry::new(vec![&CARD, &SQUAD, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-021".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-SQD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SQD"),
            "a [DATA SQUAD]-trait card satisfies group A"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "no group-B match — the rest to the bottom"
        );
    }

    // Inherited [When Attacking][OPT]: both players draw 1.
    #[test]
    fn inherited_attack_both_players_draw() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-021", "T-CAR"])); // Gaomon buried
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the attacker's controller drew 1"
        );
        assert_eq!(c.players[1].hand.len(), 1, "the opponent drew 1 as well");
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "ガオガモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::DATA_SQUAD],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "アグモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::DATA_SQUAD],
            ..CardDef::EMPTY
        };
        static FILLX: CardDef = CardDef {
            number: "T-FLX",
            name: "Fillx Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OVERLAP, &AONLY, &FILLX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].hand = vec!["BT25-021".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AON"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OVL"),
            "the overlap card is kept for (and added by) role 2"
        );
    }
}
