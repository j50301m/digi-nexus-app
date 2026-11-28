//! EX5-026 MetalGarurumon (X Antibody)（メタルガルルモンX抗体） — Digimon / Blue·Purple / Lv.6 / DP 12000 / play 12 / Mega /
//!   Data / [Cyborg]·[X-Antibody].
//! Digivolve: Blue·Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [MetalGarurumon]: Cost 1.
//! [Effect]
//!   ＜Blocker＞
//!   [When Digivolving] If [MetalGarurumon] or [X Antibody] is in this Digimon's digivolution cards,
//!     until the end of your opponent's turn, all of their Digimon gain "[When Attacking] Lose 4
//!     memory."
//!   [When Attacking] By returning 1 Digimon card from your trash to the bottom of the deck, delete 1
//!     of your opponent's Digimon with the same level as that card.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3588/Q3589 — the deletion matches the RETURNED card's LEVEL. A level-less returned card has no
//!     level, so it can delete nothing (a level-less opponent Digimon can't be matched by a
//!     level-less returned card either).
//!   Q3590 — the "[When Attacking] Lose 4 memory" grant covers opponent Digimon that ENTER later in
//!     the window (the aura is re-read every event).
//!
//! - effect[2] is grant-only; the printed field sweep does not activate it on this card.
//!
//! References: Q1829, §15-7, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_026::DELETE_PICK;
use crate::decision::prompt::catalog::ex5_026::RETURN_GATE;
use crate::decision::prompt::catalog::ex5_026::RETURN_PICK;

/// Whether a card NAMED [MetalGarurumon] or NAMED [X Antibody] is among `me`'s digivolution cards.
/// 「進化元に「メタルガルルモン」/「X抗体」がある」 — two BARE brackets ⇒ §2-3-1-2 EXACT name on both
/// halves; Q1829 answers this idiom on BT9-031, this card's earlier printing.
fn metalgaru_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex5_026::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex5_026::NAME_EXACT_2)
}

/// effect[0] `[When Digivolving]`: conditional opponent-board grant of the "[When Attacking] Lose 4
/// memory" body (effect index 2) for the window.
fn when_digivolving_grant(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !metalgaru_or_xab_in_digivolution(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        // Grant effect index 2 ("[When Attacking] Lose 4 memory") to the opponent's board (Q3590).
        effect: Some((CARD.number.to_string(), 2)),
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
        immunity: None,
    }]))
}

/// effect[1] `[When Attacking]`: by returning 1 trash Digimon to the deck bottom, delete 1 opponent
/// Digimon of that card's level.
static WHEN_ATTACKING_RETURN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| d.printed_card_type() == CardType::Digimon,
        count: CostCardCount::Exact(1),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let returned_level = paid
            .applied()
            .returned_cards(0)
            .first()
            .and_then(|id| ctx.registry.get(id))
            .map_or(CardNumber::ABSENT, |d| d.printed_level());
        {
            let mut ops: Vec<Op> = Vec::new();
            // Q3588/3589: a level-less returned card deletes nothing.
            let l = returned_level;
            if l.exists()
                && let Some(target) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().min_level(l).max_level(l),
                    false,
                    &DELETE_PICK,
                )?
            {
                ops.push(Op::Delete { iid: target });
            }
            Ok(ops_or_nothing(ops))
        }
    }),
});

/// effect[2] (GRANTED body — never scanned on the field, only surfaced by the aura): "[When
/// Attacking] Lose 4 memory". Runs as the recipient opponent Digimon's own, so its controller loses
/// 4 memory (the marker moves toward the MetalGarurumon player).
fn granted_lose_four_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -4,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-026",
    name: "メタルガルルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Blue·Purple Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [MetalGarurumon]: Cost 1 (bare-bracket exact name).
        DigivolveReq {
            name_exact: Some("メタルガルルモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If [MetalGarurumon] or [X Antibody] is in this Digimon's digivolution cards, until the end of your opponent's turn, all of their Digimon gain \"[When Attacking] Lose 4 memory.\"",
                "【進化時】このデジモンの進化元に「メタルガルルモン」/「X抗体」があるなら、相手のターン終了まで、相手のデジモン全てに「【アタック時】メモリー-4。」の効果を与える。",
                "【進化時】若此數碼寶貝的進化元中有「鋼鐵加魯魯獸」/「X抗體」，在對方回合結束前，造成對方數碼寶貝全體「【攻擊時】記憶體-4。」的效果。",
                "【进化时】若此数码宝贝的进化源中存在“钢铁加鲁鲁兽”/“X抗体”，则直到对方的回合结束为止，给与对方的所有数码宝贝“【攻击时】内存值-4。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By returning 1 Digimon card from your trash to the bottom of the deck, delete 1 of your opponent's Digimon with the same level as that card.",
                "【アタック時】自分のトラッシュから、デジモンカード1枚をデッキの下に戻すことで、戻したカードと同じLv.の相手のデジモン1体を消滅させる。",
                "【攻擊時】從我方廢卡區中，將1張數碼寶貝卡放回卡組下面，並消滅對方1隻和放回手牌的卡片相同Lv.的數碼寶貝。",
                "【攻击时】可从我方的废弃区中，将1张数码宝贝卡牌放回到卡组最下方，并消灭对方1只与被放回卡牌Lv.相同的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Lose 4 memory.",
                "【アタック時】メモリー-4。",
                "【攻擊時】記憶體-4。",
                "【攻击时】内存值-4。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_grant(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_RETURN_DELETE_STAGES,
            },
        ),
        // Q3590: the granted box also reaches later entrants.
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_lose_four_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 source named "MetalGarurumon" (satisfies the special digivolve line + the box condition).
    static MG: CardDef = CardDef {
        number: "T-MG",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A plain Blue Lv.5 base (no MetalGarurumon / X-Antibody) — the box condition fails from it.
    static PLAINBASE: CardDef = CardDef {
        number: "T-PB",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the condition at once: its name CONTAINS both
    // "MetalGarurumon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named
    // neither [MetalGarurumon] nor [X Antibody]. Q1829 answers this idiom on BT9-031, this card's
    // earlier printing.
    static MG_X5: CardDef = CardDef {
        number: "T-MGX5",
        name: "メタルガルルモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The opponent's attacker (for the granted-lose-memory test).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 opponent Digimon (the return-delete same-level target).
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.4 opponent Digimon (NOT the same level as a returned Lv.5 card).
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // [When Digivolving] with [MetalGarurumon] in the digivolution cards grants the aura; then when
    // p1's Digimon attacks on p1's turn, p1 loses 4 memory (marker moves toward p0).
    #[test]
    fn digivolve_grants_lose4_to_opponent_attacks() {
        let reg = Registry::new(vec![&CARD, &MG, &OPP, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MG"])); // digivolves into MetalGarurumon(X)
        g.players[0].hand = vec!["EX5-026".into()];
        g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into()]; // §8-1-3 draw
        g.players[0].security = vec![sec("T-BASE")]; // absorbs p1's attack (no game-end)
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed()
                .timed_auras()
                .iter()
                .any(|a| a.effect.is_some()),
            "an effect-granting aura is standing (condition met)"
        );
        // Hand the turn to p1 and have p1 attack p0.
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.turn_count = 7;
        g2.phase = Phase::Main;
        g2.memory = -3; // memory on p1's side (their turn)
        let before = g2.memory;
        let mut e2 = Engine::new(g2, &reg);
        let mut r = e2.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        // p0's MetalGarurumon has ＜Blocker＞, so p0 is offered a block decision — decline it
        // (Iids([])) rather than feed a wrong-typed answer that would busy-loop.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e2.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e2.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseCards { .. } => e2.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e2.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            e2.committed().memory,
            before + 4,
            "p1 lost 4 memory on attacking (marker moved toward p0)"
        );
    }

    // [When Digivolving] from a plain base (no MetalGarurumon / X-Antibody in dvc) → NO aura granted.
    #[test]
    fn digivolve_from_plain_base_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAINBASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        // Blue Lv.5 base → satisfies the printed Blue Lv.5 line (cost 4), condition FALSE.
        g.players[0].battle.push(inst(1, &["T-PB"]));
        g.players[0].hand = vec!["EX5-026".into()];
        g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed()
                .timed_auras()
                .iter()
                .all(|a| a.effect.is_none()),
            "no grant aura when neither [MetalGarurumon] nor [X Antibody] is in the dvc"
        );
    }

    /// Digivolves this card onto `under` via the printed Blue Lv.5 line and reports whether the
    /// opponent-side grant aura was created (= the "[MetalGarurumon]/[X Antibody] in dvc" condition).
    fn aura_granted_with_under(under: &[&str], extra: Vec<&'static CardDef>) -> bool {
        let mut defs: Vec<&'static CardDef> = vec![&CARD];
        defs.extend(extra);
        let reg = Registry::new(defs);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, under));
        g.players[0].hand = vec!["EX5-026".into()];
        g.players[0].deck = vec!["T-MGX5".into(), "T-MGX5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        e.committed()
            .timed_auras()
            .iter()
            .any(|a| a.effect.is_some())
    }

    // §2-3-1-2 / Q1829: a digivolution card whose name merely CONTAINS the bracket text (and which
    // carries the [X-Antibody] trait) is NOT a match; a card NAMED exactly "X Antibody" is.
    #[test]
    fn aura_needs_an_exactly_named_digivolution_card() {
        assert!(
            !aura_granted_with_under(&["T-MGX5"], vec![&MG_X5]),
            "\"MetalGarurumon (X Antibody)\" / the [X-Antibody] trait is neither a card NAMED \
             [MetalGarurumon] nor one NAMED [X Antibody] — no aura"
        );
        assert!(
            aura_granted_with_under(&["T-XAB", "T-MGX5"], vec![&MG_X5, &X_ANTIBODY]),
            "a card NAMED exactly \"X Antibody\" satisfies the condition"
        );
    }

    // [When Attacking]: return a Lv.5 trash Digimon to the deck bottom, delete the Lv.5 opponent
    // (the Lv.4 opponent — a different level — is NOT a legal target, Q3588).
    #[test]
    fn attack_returns_trash_and_deletes_same_level() {
        let reg = Registry::new(vec![&CARD, &MG, &FOE5, &FOE4, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // MetalGarurumon(X) over a base (so it can attack the player), not summoning-sick.
        let mut atk = inst(1, &["T-BASE", "EX5-026"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].trash = vec!["T-FOE5".into()]; // a Lv.5 Digimon to return
        g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE4"])); // Lv.4 — not same level
        g.players[1].battle.push(inst(11, &["T-FOE5"])); // Lv.5 — same level as returned
        g.players[1].security = vec![sec("T-BASE")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![11],
                        "only the same-level (Lv.5) opponent is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].deck.first().map(|card| card.as_str()) == Some("T-FOE5"),
            "returned to deck bottom"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 opponent stays"
        );
    }

    // Revert-proof for the granted-body `ActiveAt::Hand`: when MetalGarurumon ITSELF attacks (empty
    // trash → effect[1] no-op), its OWN controller does NOT lose 4 memory. If effect[2] were
    // `ActiveAt::Top` the field sweep would self-fire "Lose 4 memory" and this would fail.
    #[test]
    fn own_attack_does_not_self_lose_memory() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        let mut atk = inst(1, &["T-BASE", "EX5-026"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Empty trash ⇒ effect[1] finds no candidate and never gates.
        g.players[1].security = vec![sec("T-BASE")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            5,
            "MetalGarurumon's own attack must NOT trigger the granted 'Lose 4 memory' on itself"
        );
    }
}
