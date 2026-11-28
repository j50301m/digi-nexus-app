//! BT9-109 X Antibody（X抗体） — White Option, play cost 0. (Named "X Antibody" — a SPACE in the name; the
//! [X Antibody] TRAIT it carries / references is the §A7 STRING "X-Antibody" — a HYPHEN.)
//! Effect: While you have a Digimon in play, you may use this card without meeting its color
//!         requirements.
//!         [Security] Gain 1 memory, and add this card to its owner's hand.
//!         [Main] Place this card under 1 of your Digimon without [X Antibody] in its digivolution
//!         cards as its bottom digivolution card.
//! Inherited: [All Turns] Effects can't trash [X Antibody] in this Digimon's digivolution cards.
//!            [When Attacking] This Digimon can digivolve into a Digimon card with [X Antibody] in its
//!            traits in your hand for its digivolution cost.
//! Security: (same as the Inherited box — see below) [All Turns] Effects can't trash [X Antibody] …
//!           [When Attacking] This Digimon can digivolve into an [X Antibody]-trait card in hand …
//!
//! Q&A references: Q1917, Q1899, Q1902, Q1834, Q1923, Q1922, Q4563, Q1920, Q1921, Q1918, Q1919.

use crate::card_query::catalog::bt9_109 as query;
use crate::cards::prelude::*;

// Official terms: the JA card face writes 「X抗体」 (never katakana); the zh faces write
// 「X抗體」/“X抗体” with no space.
//
// Two DIFFERENT criteria wear the same bracket on the printed card, so every prompt below spells
// out which one it means: the `[Main]` host filter reads the card NAME ("[X Antibody] in its
// digivolution cards", §2-3-1-2), while the `[When Attacking]` box reads the TRAIT (the card face
// says "with [X Antibody] in its traits"). A prompt that just said "[X Antibody]" would leave a
// player unable to tell the two apart — the EN column carries the same "in its traits" wording the
// official EN face uses.
use crate::decision::prompt::catalog::bt9_109::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt9_109::PLACE_HOST_PICK;

/// "a card with [X Antibody] in its traits" — the §A7 trait STRING `"X-Antibody"` (HYPHEN).
fn x_antibody(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt9_109::TRAIT_EXACT_1.matches(&d)
}

/// "1 of your Digimon WITHOUT [X Antibody] in its DIGIVOLUTION CARDS" — a Digimon whose UNDER-cards
/// (every stack position below the top) include no card NAMED "X Antibody". a §2-3-1-2
/// bare-bracket NAME reference (`name_is` = printed name ∪ `also_named`, so EX5-070's "(Rule) Name:
/// Also treated as [X Antibody]" counts) — the Q1899/Q1902/Q1834 idiom; an [X-Antibody]-TRAIT
/// Digimon card among the under-cards does NOT disqualify the host.
fn host_without_x_antibody_under(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        // Only a Digimon hosts digivolution cards; the top must be a Digimon (`your_digimon`).
        let top_is_digimon =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !top_is_digimon {
            return false;
        }
        !inst
            .under_cards(ctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    })
}

/// M9 `[Main]`: "Place this card under 1 of your Digimon without [X Antibody] in its
/// digivolution cards as its bottom digivolution card." The used Option is in-flight; the marker op
/// `Op::PlaceThisOptionUnderDigimon` buries it (instead of the §9-1-5 trash).
fn main_place_self_under(ctx: &Ctx) -> RunResult {
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| host_without_x_antibody_under(ctx, iid.clone()))
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing); // no eligible host → mandatory placement can't happen
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionUnderDigimon {
        host,
    }]))
}

/// `color_waiver`: while you have ANY field Digimon, the white requirement is waived.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |_| true)
}

/// inherited `[When Attacking]`: the carrier may digivolve into a hand [X-Antibody] Digimon card for
/// its digivolution cost (requirements NOT ignored, Q1918).
fn inherited_when_attacking_digivolve_from_hand(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // An [X-Antibody]-trait Digimon card in hand whose printed line accepts the carrier's current
    // top (Q1918: the requirements are NOT ignored).
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt9_109::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| x_antibody(d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // no valid candidate / declined the "can digivolve"
    }
    let opts: Vec<CardId> = cands.iter().filter_map(|&i| hand.get(i).cloned()).collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_index) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: me,
        hand_index,
        payment: Payment::PrintedCost { discount: 0 }, // "for its digivolution cost"
        requirements: crate::effect_evolution::catalog::bt9_109::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-109",
    name: "X抗体",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    traits: &[crate::TypeTrait::X_ANTIBODY],
    color_waiver: Some(waiver),
    // Inherited[0] `[All Turns]`: "Effects can't trash [X Antibody] in this Digimon's
    // digivolution cards" — live exactly while buried (`ActiveAt::Inherited`), landing the
    // per-under-card guard on the CARRIER (`Scope::This`). NAME-keyed, so it protects every
    // "X Antibody"-named card in that stack (itself, a second copy merged in by DNA, EX5-070
    // via its name alias), and it is read at the digivolution-trash sites for ANY source.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                &crate::card_query::catalog::bt9_109::PRINTED_1,
            ))],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Place this card under 1 of your Digimon without [X Antibody] in its digivolution cards as its bottom digivolution card.",
                "【メイン】このカードを進化元に「X抗体」がない自分のデジモン1体の進化元の下に置く。",
                "【主要】將這張卡片放置在我方1隻進化元沒有「X抗體」的數碼寶貝的進化元下面。",
                "【主要】将此卡牌置于我方1只进化源中没有“X抗体”的数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-r0",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Gain 1 memory, and add this card to its owner's hand.",
                "【セキュリティ】メモリー+1し、このカードを手札に加える。",
                "【安全區】記憶體+1，並將這張卡片加入手牌。",
                "【安防】内存值+1，且此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r2",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon can digivolve into a Digimon card with [X Antibody] in its traits in your hand for its digivolution cost.",
                "【アタック時】このデジモンを、手札の特徴に「X抗体」を持つデジモンカード1枚にコストを支払って進化できる。",
                "【攻擊時】此數碼寶貝，可以耗費消耗值進化為手牌中1張擁有「X抗體」特徵的數碼寶貝卡。",
                "【攻击时】可以支付费用，将此数码宝贝进化成手牌中1张拥有“X抗体”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![
                        Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                        Op::ReturnThisSecurityCard,
                    ]))
                },
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_place_self_under(ctx),
        }),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_digivolve_from_hand(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier Digimon (Lv.3 base) that BT9-109 sits under; it digivolves into an [X-Antibody] hand card.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand [X-Antibody] Lv.4 card whose printed line is "[Digivolve] from Lv.3 white cost 2" — accepts BASE.
    static XHAND: CardDef = CardDef {
        number: "T-XH",
        name: "Xantimon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A hand Digimon WITHOUT [X-Antibody] — NOT an inherited-box target.
    static PLAINHAND: CardDef = CardDef {
        number: "T-PH",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // color_waiver: while you have ANY field Digimon, the white 0-cost Option is usable.
    #[test]
    fn color_waiver_with_any_digimon() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // any field Digimon → waiver
        g.players[0].hand = vec!["BT9-109".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "any field Digimon waives the white colour requirement"
        );
    }

    // [Security]: gain 1 memory AND add this card to its owner's hand.
    #[test]
    fn security_gains_memory_and_returns_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-BASE"])); // p1 attacker
        g.players[0].security = vec!["BT9-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT9-109"),
            "[Security] added itself to hand"
        );
        // The [Security] runs with the DEFENDER (p0) as controller; `game.memory` is p0-signed, so a
        // +1 gain for p0 moves it from 0 to +1.
        assert_eq!(
            c.memory, 1,
            "[Security] gained 1 memory for the defender (p0 side)"
        );
    }

    // inherited [When Attacking]: while buried under a carrier, the carrier may digivolve into a hand
    // [X-Antibody] card for its line cost (2). A non-[X-Antibody] hand card is NOT offered.
    #[test]
    fn inherited_when_attacking_digivolves_into_hand_x_antibody() {
        let reg = Registry::new(vec![&CARD, &BASE, &XHAND, &PLAINHAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        // iid 1: a carrier (Basemon) with BT9-109 buried underneath as a digivolution card.
        g.players[0].battle.push(inst(1, &["BT9-109", "T-BASE"]));
        g.players[0].hand = vec!["T-XH".into(), "T-PH".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3]; // §8-1-3 bonus-draw filler
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the digivolve
                DecisionKind::ChooseCards { options, .. } => {
                    // only the [X-Antibody] hand card is offered (PLAINHAND excluded).
                    assert!(
                        options.iter().all(|o| o.as_str() == "T-XH"),
                        "only the [X-Antibody] hand card"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let d1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            d1.stack_top().map(String::as_str),
            Some("T-XH"),
            "the carrier digivolved into the hand [X-Antibody] card"
        );
        assert!(
            d1.stack().contains(&"BT9-109".to_string()),
            "BT9-109 stayed buried as a dv card"
        );
    }

    // Q1918: the requirements are NOT ignored. An [X-Antibody] hand card whose only line wants a
    // GREEN Lv.3 refuses the white carrier, so the gate is never offered.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        static XHAND_GREEN_LINE: CardDef = CardDef {
            number: "T-XHG",
            name: "Xantigreenmon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::X_ANTIBODY],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &XHAND_GREEN_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT9-109", "T-BASE"]));
        g.players[0].hand = vec!["T-XHG".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(!saw_gate, "no accepting hand card → no gate is offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT9-109".to_string(), "T-BASE".to_string()]),
            "the stack is unchanged"
        );
        assert_eq!(c.players[0].hand, ["T-XHG"], "the card stayed in hand");
        assert_eq!(c.memory, 6, "nothing was paid");
    }

    // M9 [Main] place-self-under: using the Option buries it under the chosen host (without
    // [X Antibody] in its dv-cards) as the BOTTOM digivolution card — NOT the §9-1-5 trash.
    #[test]
    fn main_places_used_option_under_host() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // a host candidate (without [X Antibody] dv)
        g.players[0].hand = vec!["BT9-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The used Option became the BOTTOM digivolution card of the host (not trashed).
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT9-109"),
            "not trashed — it was placed under"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT9-109"),
            "placed as the bottom dv card"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-BASE"),
            "host top unchanged"
        );
    }

    // M9 + : a host whose dv-cards ALREADY contain a card NAMED "X Antibody" is NOT an
    // eligible host — with no other Digimon the box has no target, so the used Option falls to
    // the §9-1-5 trash.
    #[test]
    fn main_skips_host_with_x_antibody_named_under() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        // host iid 1: T-BASE over a buried BT9-109 (the card NAMED "X Antibody") → NOT eligible.
        g.players[0].battle.push(inst(1, &["BT9-109", "T-BASE"]));
        g.players[0].hand = vec!["BT9-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // No eligible host → no host pick is offered.
            assert!(
                !matches!(
                    e.decision().expect("d").kind,
                    DecisionKind::ChooseDigimon { .. }
                ),
                "no host pick"
            );
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT9-109"),
            "no eligible host → §9-1-5 trash"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack(),
            vec!["BT9-109".to_string(), "T-BASE".to_string()],
            "the second copy was not placed under the ineligible host"
        );
    }

    // Differential: "[X Antibody]" is a §2-3-1-2 NAME reference, NOT the trait — a host
    // with an [X-Antibody]-TRAIT (but differently named) under-card IS eligible (Q1899/Q1902/Q1834
    // idiom: the trait does not count).
    #[test]
    fn main_offers_host_with_x_antibody_trait_under() {
        // An [X-Antibody]-trait under-card named "Xundermon" — trait yes, name no.
        static XUNDER: CardDef = CardDef {
            number: "T-XU",
            name: "Xundermon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::X_ANTIBODY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &XUNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XU", "T-BASE"]));
        g.players[0].hand = vec!["BT9-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .cloned()
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT9-109"),
            "a trait-only under-card does not disqualify the host — placed at the bottom"
        );
    }

    // ---- : the inherited [All Turns] per-under-card trash guard ----

    /// A per-test board card whose `[Main]` emits one fixed op batch against carrier iid 10.
    macro_rules! trasher {
        ($name:ident, $num:literal, $($op:tt)*) => {
            static $name: CardDef = CardDef {
                number: $num,
                name: $num,
                card_type: CardType::Digimon,
                colors: &[Color::Red],
                level: CardNumber::new(3),
                dp: CardNumber::new(1000),
                play_cost: CardNumber::new(1),
                effects: &[Effect::new(When::Main, EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
uses_per_turn: 0,
                    condition: None,
                    run: |ctx| Ok(ctx.test_expose_outcome(crate::Outcome::Sequence(vec![$($op)*]))),
                })],
                ..CardDef::EMPTY
            };
        };
    }

    trasher!(
        TRASH_BOTTOM1,
        "T-TB1",
        crate::OpData::TrashBottomDigivolution {
            iid: 10,
            count: Declared::Fixed(1)
        }
    );
    trasher!(
        TRASH_BOTTOM2,
        "T-TB2",
        crate::OpData::TrashBottomDigivolution {
            iid: 10,
            count: Declared::Fixed(2)
        }
    );
    trasher!(
        TRASH_TOP1,
        "T-TT1",
        crate::OpData::TrashTopDigivolution { iid: 10, count: 1 }
    );
    trasher!(
        TRASH_TOP2,
        "T-TT2",
        crate::OpData::TrashTopDigivolution { iid: 10, count: 2 }
    );
    trasher!(
        TRASH_CHOSEN1,
        "T-TC1",
        crate::OpData::TrashChosenDigivolution {
            iid: 10,
            count: Declared::Fixed(1),
            digiburst: true,
            selected: None,
        }
    );
    trasher!(
        TRASH_AT0,
        "T-TA0",
        crate::OpData::TrashDigivolutionAt {
            iid: 10,
            stack_indices: vec![0]
                .into_iter()
                .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                .collect(),
            count: None,
        }
    );
    trasher!(
        TRASH_AT01,
        "T-TA1",
        crate::OpData::TrashDigivolutionAt {
            iid: 10,
            stack_indices: vec![0, 1]
                .into_iter()
                .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                .collect(),
            count: None,
        }
    );
    trasher!(
        TRASH_BOTTOM3,
        "T-TB3",
        crate::OpData::TrashBottomDigivolution {
            iid: 10,
            count: Declared::Fixed(3)
        }
    );
    trasher!(
        TRASH_AT012,
        "T-TA2",
        crate::OpData::TrashDigivolutionAt {
            iid: 10,
            stack_indices: vec![0, 1, 2]
                .into_iter()
                .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                .collect(),
            count: None,
        }
    );
    trasher!(
        TRASH_AT0123,
        "T-TA3",
        crate::OpData::TrashDigivolutionAt {
            iid: 10,
            stack_indices: vec![0, 1, 2, 3]
                .into_iter()
                .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                .collect(),
            count: None,
        }
    );
    trasher!(DELETER, "T-DEL", crate::OpData::Delete { iid: 10 });
    trasher!(RETURNER, "T-RTH", crate::OpData::ReturnToHand { iid: 10 });
    trasher!(
        DECKER,
        "T-RTD",
        crate::OpData::ReturnToDeckBottom {
            iid: 10,
            top: false
        }
    );
    trasher!(
        DEDIG3,
        "T-DDG",
        crate::OpData::DeDigivolve { iid: 10, max: 3 }
    );
    trasher!(
        DEDIG1,
        "T-DD1",
        crate::OpData::DeDigivolve { iid: 10, max: 1 }
    );
    trasher!(
        DEDIG2,
        "T-DD2",
        crate::OpData::DeDigivolve { iid: 10, max: 2 }
    );
    trasher!(
        RET_BOTTOM,
        "T-RTB",
        crate::OpData::ReturnDigivolutionCardsToDeckBottom {
            order: PlacementOrder::Choose,
            host: 10,
            cards: crate::UnderCardSetData::Chosen(
                vec![0]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                    .collect()
            ),
        }
    );
    // Makes the Tamer carrier a §4-3 field Digimon for the turn, THEN trashes its bottom stacked
    // card — the N4 (BT12-092 Marcus) shape the guard's `is_field_digimon` gate must cover.
    trasher!(
        TREAT_THEN_TRASH,
        "T-TTT",
        crate::OpData::TreatTamerAsDigimon {
            iid: 10,
            dp: 3000,
            duration: crate::DurationData::ThisTurn
        },
        crate::OpData::TrashBottomDigivolution {
            iid: 10,
            count: Declared::Fixed(1)
        }
    );

    /// The carrier's plain Lv.4 top card.
    static TOPMON: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    /// A Digi-Egg for the Q1921 worked example (the bottom card under the buried [X Antibody]).
    static EGGMON: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// A Lv.5 top for the ＜De-Digivolve＞ peel test.
    static LV5MON: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    /// A Tamer top — its stored cards are NOT digivolution cards ("this Digimon").
    static TAMERMON: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamerson",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// A ＜Fragment≪1≫＞ carrier for the prevent-cost pool test.
    static FRAGMON: CardDef = CardDef {
        number: "T-FRG",
        name: "Fragmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Fragment { count: 1 }],
        ..CardDef::EMPTY
    };
    /// ＜Fragment≪2≫＞ — the count ≥ 2 differential (a guard-shrunk pool may still be big enough).
    static FRAGMON2: CardDef = CardDef {
        number: "T-FR2",
        name: "Fragmon II",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Fragment { count: 2 }],
        ..CardDef::EMPTY
    };

    /// Drive `action` to Idle with default answers (yes to gates, first option on picks).
    fn drive(e: &mut Engine, action: Action) {
        let mut r = e.act(action);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
    }

    /// Whether the run logged an accepted ＜Fragment＞ prevention — the line the engine emits only
    /// once the cost is paid in full.
    fn fragment_prevented(e: &Engine) -> bool {
        e.events().iter().any(|ev| {
            matches!(
                ev,
                ClientEvent::EffectActivated {
                    timing: Some(EffectTiming::Prevent),
                    prevent_kw: Some(kw),
                    ..
                } if kw == "Fragment"
            )
        })
    }

    /// p0 trasher iid 1 vs the guarded carrier iid 10 on `carrier_side` with `stack`.
    fn guard_game(trasher: &'static CardDef, carrier_side: usize, stack: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[trasher.number]));
        g.players[carrier_side].battle.push(inst(10, stack));
        g
    }

    // Q1922 + any-source: an OPPONENT's "trash the bottom 2 digivolution cards" over an
    // [X Antibody] bottom card trashes ONLY the card above it (fixed positions, no substitution).
    #[test]
    fn guard_bottom_trash_skips_x_antibody_per_position() {
        let reg = Registry::new(vec![&CARD, &BASE, &TOPMON, &TRASH_BOTTOM2]);
        let g = guard_game(&TRASH_BOTTOM2, 1, &["BT9-109", "T-BASE", "T-TOP"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        let carrier = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            carrier.stack(),
            vec!["BT9-109".to_string(), "T-TOP".to_string()],
            "only the card above [X Antibody] was trashed (Q1922)"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-BASE"));
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT9-109"),
            "the guarded card never reached the trash"
        );
    }

    // Q1923 (any-source), asserted at EACH of the four per-card trash handlers: the source scope is
    // applied per handler, so one of them quietly reverting to opponent-only (the shape of the
    // whole-stack immunity it sits beside) must fail HERE rather than pass on a sibling's coverage.
    // Carrier and trasher are both p0's; the single digivolution card is guarded ⇒ nothing happens
    // (positional: the examined position is skipped; chosen: it is picked and then stays).
    #[test]
    fn guard_blocks_owners_own_effect_trash_on_every_handler() {
        for trasher in [&TRASH_BOTTOM1, &TRASH_TOP1, &TRASH_AT0, &TRASH_CHOSEN1] {
            let reg = Registry::new(vec![&CARD, &TOPMON, trasher]);
            let g = guard_game(trasher, 0, &["BT9-109", "T-TOP"]);
            let mut e = Engine::new(g, &reg);
            drive(&mut e, Action::ActivateMain { iid: 1 });
            let c = e.committed();
            let carrier = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("on field");
            assert_eq!(
                carrier.stack(),
                vec!["BT9-109".to_string(), "T-TOP".to_string()],
                "{}: an own-side effect trash is barred too (Q1923)",
                trasher.number
            );
            assert!(
                c.players[0].trash.is_empty(),
                "{}: nothing was trashed",
                trasher.number
            );
        }
    }

    // The TOP-digivolution mirror: count 1 examines only the guarded position (nothing trashed);
    // count 2 skips it and trashes the next one down.
    #[test]
    fn guard_top_trash_skips_x_antibody_per_position() {
        let reg = Registry::new(vec![&CARD, &BASE, &TOPMON, &TRASH_TOP1, &TRASH_TOP2]);
        let mut g = guard_game(&TRASH_TOP1, 1, &["T-BASE", "BT9-109", "T-TOP"]);
        g.players[0].battle.push(inst(2, &["T-TT2"]));
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        {
            let c = e.committed();
            let carrier = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("on field");
            assert_eq!(
                carrier.stack(),
                vec![
                    "T-BASE".to_string(),
                    "BT9-109".to_string(),
                    "T-TOP".to_string()
                ],
                "top-1's only examined position is guarded → nothing trashed"
            );
        }
        drive(&mut e, Action::ActivateMain { iid: 2 });
        let c = e.committed();
        let carrier = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            carrier.stack(),
            vec!["BT9-109".to_string(), "T-TOP".to_string()],
            "top-2 skips the guarded position and trashes the next one down"
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "BT9-109"));
    }

    // The chosen-index shape: picking ONLY the guarded position is a no-op; picking both trashes
    // just the unguarded one.
    #[test]
    fn guard_chosen_index_trash_drops_guarded_positions() {
        let reg = Registry::new(vec![&CARD, &BASE, &TOPMON, &TRASH_AT0, &TRASH_AT01]);
        let mut g = guard_game(&TRASH_AT0, 1, &["BT9-109", "T-BASE", "T-TOP"]);
        g.players[0].battle.push(inst(2, &["T-TA1"]));
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        {
            let c = e.committed();
            let carrier = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("on field");
            assert_eq!(
                carrier.stack().len(),
                3,
                "choosing only the guarded position trashes nothing"
            );
        }
        drive(&mut e, Action::ActivateMain { iid: 2 });
        let c = e.committed();
        let carrier = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            carrier.stack(),
            vec!["BT9-109".to_string(), "T-TOP".to_string()],
            "choosing both positions trashes only the unguarded one"
        );
    }

    // "this Digimon's digivolution cards": under a TAMER top the same buried card grants no
    // guard — its stack cards are §4-4-2 stored cards, and the bottom trash goes through.
    #[test]
    fn no_guard_under_a_tamer_top() {
        let reg = Registry::new(vec![&CARD, &TAMERMON, &TRASH_BOTTOM1]);
        let g = guard_game(&TRASH_BOTTOM1, 0, &["BT9-109", "T-TAM"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT9-109"),
            "no digivolution cards under a Tamer → no guard"
        );
    }

    // §4-7-8 whole-stack leave is a RULE consequence, not an effect trashing digivolution
    // cards — deleting the carrier sends [X Antibody] to the trash with the rest of the stack.
    #[test]
    fn guard_does_not_block_whole_stack_deletion() {
        let reg = Registry::new(vec![&CARD, &BASE, &TOPMON, &DELETER]);
        let g = guard_game(&DELETER, 1, &["BT9-109", "T-BASE", "T-TOP"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        assert!(c.players[1].battle.iter().all(|i| i.iid != 10), "deleted");
        for card in ["BT9-109", "T-BASE", "T-TOP"] {
            assert!(
                c.players[1].trash.iter().any(|x| x == card),
                "{card} reached the trash with the whole stack"
            );
        }
    }

    // Q1921. The guard is never consulted on this path: the peel takes TOP cards, not
    // digivolution cards (Q4563). Here it runs out of stack — [X Antibody] is the BOTTOM card, so
    // the `len <= 1` stop leaves it on top. What takes it is the §17-1-3-2-2 rule check on the
    // board the peel left behind — Q1921, official English, verbatim: "As with Digimon without DP,
    // this card can't exist in the battle area as the top card, therefore it's trashed." A RULE
    // trash is outside the reach of "effects can't trash", which is why the guarded card goes.
    #[test]
    fn dedigivolve_surfaces_x_antibody_and_the_rule_trashes_it() {
        let reg = Registry::new(vec![&CARD, &TOPMON, &LV5MON, &DEDIG3]);
        let g = guard_game(&DEDIG3, 1, &["BT9-109", "T-TOP", "T-LV5"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "[X Antibody] can't be in the battle area on its own → the whole instance is gone"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "BT9-109"),
            "Q1921: the rules trash it, and its own 'effects can't trash' guard does not bar them"
        );
    }

    // The ruling's OTHER half, on the ruling's own board: the cards still UNDER the surfaced
    // [X Antibody] go with it (§4-7-8), not just the surfaced card. Bottom-to-top egg → Lv.3 →
    // [X Antibody] → Lv.5; ＜De-Digivolve 1＞ takes the Lv.5 and the declared count runs out,
    // leaving the [X Antibody] on top. (Since ruling 58 the count is the only thing that stops the
    // strip there — a ＜De-Digivolve 3＞ peels the [X Antibody] too; see
    // `dedigivolve_2_peels_the_x_antibody_it_reaches_as_a_top_card`.)
    //
    // "If this card has other digivolution cards under it, they are also trashed" is asserted over
    // EVERY pile the instance carries, not just the face-up stack: §4-7-9 face-down digivolution
    // cards and link cards leave on the same `remove_battle_instance` / `trash_whole_stack` exit,
    // so pinning one pile and not the others would let a future split of that exit pass here.
    #[test]
    fn the_whole_stack_under_the_surfaced_x_antibody_goes_too() {
        let reg = Registry::new(vec![
            &CARD, &EGGMON, &BASE, &LV5MON, &TOPMON, &TAMERMON, &DEDIG1,
        ]);
        let mut g = guard_game(&DEDIG1, 1, &["T-EGG", "T-BASE", "BT9-109", "T-LV5"]);
        if let Some(carrier) = g.players[1].battle.iter_mut().find(|i| i.iid == 10) {
            carrier.push_facedown_bottom("T-TAM".into());
            carrier.links_mut().push("T-TOP".into());
        }
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        assert!(c.players[1].battle.iter().all(|i| i.iid != 10), "gone");
        for card in ["T-LV5", "BT9-109", "T-BASE", "T-EGG"] {
            assert!(
                c.players[1].trash.iter().any(|x| x == card),
                "{card} reached the trash: the peeled top, then the rule-trashed stack"
            );
        }
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-TAM"),
            "the §4-7-9 face-down digivolution pile went with the instance too"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-TOP"),
            "so did the link cards"
        );
    }

    // Ruling 58, the half that CHANGED: a strip that reaches this card as the TOP
    // takes it. §16-12-6 runs the declared count across a card-category change, and Q4563 puts a
    // top-card removal outside "an effect trashes digivolution cards" — which is the only thing
    // this card's guard forbids. Before ruling 58 the peel halted here because the card has no
    // level, which read as an immunity the card face does not print. The Lv.3 underneath survives:
    // this board never reaches the §17-1-3-2-2 sweep at all.
    #[test]
    fn dedigivolve_2_peels_the_x_antibody_it_reaches_as_a_top_card() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV5MON, &DEDIG2]);
        let g = guard_game(&DEDIG2, 1, &["T-BASE", "BT9-109", "T-LV5"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        let carrier = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the Lv.3 is a legal top card, so the instance is still there");
        assert_eq!(
            carrier.stack(),
            vec!["T-BASE".to_string()],
            "both top cards came off — the guard covers digivolution cards, not the top"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "BT9-109"),
            "the peel itself trashed it, with no rule check involved"
        );
    }

    // "Can't TRASH" only: a non-trash move of the very same under-card (BT10-086's own cost is
    // "return [X Antibody] to the deck bottom") stays open.
    #[test]
    fn guard_does_not_block_return_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &BASE, &TOPMON, &RET_BOTTOM]);
        let mut g = guard_game(&RET_BOTTOM, 1, &["BT9-109", "T-BASE", "T-TOP"]);
        g.players[1].deck = vec!["T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("BT9-109"),
            "returning the guarded card to the deck bottom is a move, not a trash"
        );
        let carrier = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            carrier.stack(),
            vec!["T-BASE".to_string(), "T-TOP".to_string()]
        );
    }

    #[test]
    fn fragment_requires_enough_trashable_sources_before_declaration() {
        let reg = Registry::new(vec![&CARD, &BASE, &FRAGMON, &FRAGMON2, &DELETER]);
        for pile in [
            vec!["BT9-109", "T-FRG"],
            vec!["BT9-109", "BT9-109", "T-FR2"],
            vec!["BT9-109", "T-BASE", "T-FR2"],
        ] {
            let mut e = Engine::new(guard_game(&DELETER, 1, &pile), &reg);
            assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
            assert!(!fragment_prevented(&e));
            assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            assert!(
                unaffected(&e).is_empty(),
                "no source-trash attempt was declared"
            );
        }
        let mut e = Engine::new(guard_game(&DELETER, 1, &["T-BASE", "T-FRG"]), &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        assert!(fragment_prevented(&e));
    }

    #[test]
    fn fragment_keeps_protected_sources_visible_and_rejects_their_selection() {
        let reg = Registry::new(vec![&CARD, &BASE, &FRAGMON2, &DELETER]);
        let mut e = Engine::new(
            guard_game(&DELETER, 1, &["BT9-109", "T-BASE", "T-BASE", "T-FR2"]),
            &reg,
        );
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.untrashable_options, vec![0]);
        assert!(
            matches!(&e.decision().unwrap().kind, DecisionKind::ChooseCards { options, positions, .. }
            if options == &["BT9-109", "T-BASE", "T-BASE"] && positions == &[0, 1, 2])
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::Idle
        );
        assert!(fragment_prevented(&e));
        assert_eq!(
            e.committed().players[1].battle[0].stack(),
            vec!["BT9-109", "T-FR2"]
        );
    }

    /// The `ClientEvent::EffectUnaffected`s of a run, in the order they were pushed.
    fn unaffected(e: &Engine) -> Vec<ClientEvent> {
        e.events()
            .iter()
            .filter(|ev| matches!(ev, ClientEvent::EffectUnaffected { .. }))
            .cloned()
            .collect()
    }

    // N4 (BT12-092 Marcus): a TAMER carrier "also treated as a Digimon" IS a §4-3-1 field Digimon,
    // so its stacked cards ARE digivolution cards and the guard applies. The gate must therefore be
    // the shared `is_field_digimon`, not a hand-rolled `card_type == Digimon` read — the effect
    // below grants the treat-as and trashes in the SAME run, so a card-type read lets the trash
    // through. Contrast `no_guard_under_a_tamer_top` (a plain Tamer, no guard).
    #[test]
    fn guard_applies_on_a_treated_as_digimon_tamer_carrier() {
        let reg = Registry::new(vec![&CARD, &TAMERMON, &TREAT_THEN_TRASH]);
        let g = guard_game(&TREAT_THEN_TRASH, 0, &["BT9-109", "T-TAM"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            carrier.stack(),
            vec!["BT9-109".to_string(), "T-TAM".to_string()],
            "the treated-as-Digimon Tamer's stacked [X Antibody] is guarded"
        );
        assert!(c.players[0].trash.is_empty(), "nothing was trashed");
    }

    // Several protected cards in one stack, by BOTH routes the NAME criterion admits: two printed
    // copies of [X Antibody] and EX5-070, whose "(Rule) Name: Also treated as [X Antibody]" is an
    // `also_named` alias (§2-3-4-3). Choosing every digivolution position trashes only the one
    // card that is neither.
    #[test]
    fn guard_covers_every_named_copy_including_the_name_alias() {
        let ex5 = &crate::cards::card_ex5_070::CARD;
        let reg = Registry::new(vec![&CARD, ex5, &BASE, &TOPMON, &TRASH_AT0123]);
        let g = guard_game(
            &TRASH_AT0123,
            1,
            &["BT9-109", "EX5-070", "BT9-109", "T-BASE", "T-TOP"],
        );
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        let carrier = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            carrier.stack(),
            vec![
                "BT9-109".to_string(),
                "EX5-070".to_string(),
                "BT9-109".to_string(),
                "T-TOP".to_string()
            ],
            "both printed copies AND the name-alias card survived; only the plain card was trashed"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-BASE".to_string()],
            "exactly one card reached the trash"
        );
    }

    // Index alignment on a deep stack with the guarded card in the MIDDLE (unguarded cards both
    // below and above it): the chosen-index route removes around it, and the bottom walk keeps
    // consuming its `count` while stepping over it.
    #[test]
    fn guard_holds_mid_stack_while_neighbours_are_trashed() {
        let reg = Registry::new(vec![&CARD, &BASE, &TOPMON, &TRASH_AT012, &TRASH_BOTTOM3]);
        // Chosen indices 0,1,2 over [T-BASE, BT9-109, T-BASE, T-TOP].
        let g = guard_game(&TRASH_AT012, 1, &["T-BASE", "BT9-109", "T-BASE", "T-TOP"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        {
            let c = e.committed();
            let carrier = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("on field");
            assert_eq!(
                carrier.stack(),
                vec!["BT9-109".to_string(), "T-TOP".to_string()],
                "both neighbours trashed, the mid-stack guarded card kept (indices stayed aligned)"
            );
        }
        // Same board, bottom-3 walk: position 0 trashed, the shifted guarded card stepped over,
        // the next one trashed.
        let g = guard_game(&TRASH_BOTTOM3, 1, &["T-BASE", "BT9-109", "T-BASE", "T-TOP"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        let carrier = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            carrier.stack(),
            vec!["BT9-109".to_string(), "T-TOP".to_string()],
            "the bottom walk stepped over the guarded card and trashed the one beyond it"
        );
        assert_eq!(c.players[1].trash.len(), 2);
    }

    // §4-7-8 again, on the NON-deletion whole-stack leaves: returning the carrier to hand or to the
    // deck bottom takes its digivolution cards to the trash with it — that is the rule following a
    // card leaving the field, not an effect trashing digivolution cards.
    #[test]
    fn guard_does_not_block_whole_stack_return_leaves() {
        for (trasher, label) in [(&RETURNER, "return to hand"), (&DECKER, "return to deck")] {
            let reg = Registry::new(vec![&CARD, &BASE, &TOPMON, trasher]);
            let g = guard_game(trasher, 1, &["BT9-109", "T-BASE", "T-TOP"]);
            let mut e = Engine::new(g, &reg);
            drive(&mut e, Action::ActivateMain { iid: 1 });
            let c = e.committed();
            assert!(
                c.players[1].battle.iter().all(|i| i.iid != 10),
                "{label}: the carrier left the field"
            );
            assert!(
                c.players[1].trash.iter().any(|x| x == "BT9-109"),
                "{label}: the guarded card went with the stack (§4-7-8)"
            );
            assert!(c.players[1].trash.iter().any(|x| x == "T-BASE"));
        }
    }
}
