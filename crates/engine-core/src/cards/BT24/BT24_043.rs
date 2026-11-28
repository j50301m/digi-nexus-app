//! BT24-043 Tapirmon（バクモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Holy Beast]/[Iliad]/[TS].
//! Digivolve: Green Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Shaman] trait or
//!     with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits and 1
//!     card with the [TS] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited] [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.
//! [Security] (none)
//! (no official Q&A)
//!
//! - 「特徴に「獣」を含む」 is a trait-fragment read (Q3377: 獣型, 獣人型, 聖獣型, 水棲獣人型 …);
//!   水棲哺乳類型 carries no 「獣」, which is what the English "other than [Sea Animal]" spells out.

use crate::card_query::catalog::bt24_043 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_043::GROUP_SHAMAN_OR_BEASTLIKE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_043::GROUP_TS;

use crate::decision::prompt::catalog::bt24_043::ADD_BEAST_PICK;
use crate::decision::prompt::catalog::bt24_043::ADD_TS_PICK;
use crate::decision::prompt::catalog::bt24_043::SUSPEND_PICK;

/// 「特徴に「獣」を含むか特徴に「神人型」を持つデジモンカード」 — the fragment read for the 含む
/// half. 水棲哺乳類型 has no 「獣」, which is what the English "other than [Sea Animal]" spells out.
fn shaman_or_beastlike(c: &impl CardTraits) -> bool {
    c.is_digimon_card()
        && (c.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN)
            || c.matches_trait(&query::TRAIT_EXACT_2))
}

/// `[On Play]`: reveal 3, add 1 Shaman/Beast-like Digimon + 1 [TS] card, rest to the deck bottom.
fn reveal_add_two(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the Shaman/Beast-like add and the [TS] add are roles over the same
            // reveal — the groups may overlap (a [TS] Beast), and "two distinct cards" is the window's
            // unconditional cross-role exclusion.
            let beast_offsets = revealed_offsets_where(&revealed, shaman_or_beastlike);
            let ts_offsets =
                revealed_offsets_where(&revealed, |r| r.matches_trait(&query::TRAIT_EXACT_TS));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_BEAST_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SHAMAN_OR_BEASTLIKE.clone()),
                            eligible: joint_first_role_cands(&beast_offsets, &ts_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TS_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TS.clone()),
                            eligible: ts_offsets,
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

/// inherited `[When Attacking][OPT]`: suspend 1 opponent Digimon (mandatory pick).
fn inherited_suspend(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT24-043",
    name: "バクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体をレストさせる。",
                "【攻擊時】［每回合1次］使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝转换为休息状态。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Shaman] trait or with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits and 1 card with the [TS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「獣」を含むか特徴に「神人型」を持つデジモンカード1枚と特徴に「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張含有「獸」特徵或擁有「神人型」特徵的數碼寶貝卡和1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“兽”或拥有“神人型”特征的数码宝贝卡牌和1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| reveal_add_two(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BEAST: CardDef = CardDef {
        number: "T-BEAST",
        name: "Beastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HOLY_BEAST], // contains 「獣」
        ..CardDef::EMPTY
    };
    // A [Sea Animal]-ONLY Digimon: excluded by "other than [Sea Animal]".
    static SEA: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static TS_TAMER: CardDef = CardDef {
        number: "T-TST",
        name: "TSTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(2) && r.cost == 0)
        );
        // The predicate: 聖獣型 matches via the 「獣」 fragment; 水棲哺乳類型 is
        // carved out; a [Shaman] Digimon matches directly.
        assert!(shaman_or_beastlike(&crate::LiveCard::loose(&BEAST)));
        assert!(
            !shaman_or_beastlike(&crate::LiveCard::loose(&SEA)),
            "other than [Sea Animal]"
        );
        assert!(
            !shaman_or_beastlike(&crate::LiveCard::loose(&TS_TAMER)),
            "a Digimon card only"
        );
    }

    // [On Play]: reveal 3 (Beast Digimon / TS Tamer / filler) → both adds go to the hand, the
    // filler returns to the deck bottom.
    #[test]
    fn on_play_adds_one_of_each_group() {
        let reg = Registry::new(vec![&CARD, &BEAST, &TS_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-043".into()];
        // Deck top → bottom: BEAST, TS_TAMER, FILLER (top = Vec tail).
        g.players[0].deck = vec!["T-FILL".into(), "T-TST".into(), "T-BEAST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        assert!(c.players[0].hand.iter().any(|h| h == "T-BEAST"));
        assert!(c.players[0].hand.iter().any(|h| h == "T-TST"));
        assert_eq!(
            c.players[0].deck,
            vec!["T-FILL".to_string()],
            "the rest returned to the deck bottom"
        );
    }

    // "Other than [Sea Animal]": a Sea-Animal-only Digimon is not offered for the first add —
    // only the [TS] add happens.
    #[test]
    fn sea_animal_is_excluded() {
        let reg = Registry::new(vec![&CARD, &SEA, &TS_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-043".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-TST".into(), "T-SEA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                    // Same check on the merged window: the beast role has NO candidate — the
                    // [Sea Animal]-only Digimon is excluded; only the [TS] role can pick.
                    assert!(
                        roles.first().is_some_and(|role| role
                            .groups
                            .iter()
                            .all(|gr| gr.eligible.is_empty())),
                        "only the [TS] pick is offered — [Sea Animal] is excluded"
                    );
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|h| h == "T-TST"));
        assert!(
            !c.players[0].hand.iter().any(|h| h == "T-SEA"),
            "the Sea Animal Digimon was not added"
        );
    }

    // Inherited [When Attacking][OPT]: the carrier's attack suspends 1 opponent Digimon.
    #[test]
    fn inherited_when_attacking_suspends() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-043", "T-TOP"], false));
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "the inherited [When Attacking] suspended the opponent's Digimon"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "アイギオモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::TS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "グリズモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::BEAST],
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
        g.players[0].hand = vec!["BT24-043".into()];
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
