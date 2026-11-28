//! BT22-042 Nyabootmon（ニャブートモン） — Digimon / Yellow / Lv.7 / DP 14000 / play 14 / Mega / Virus /
//!   [Puppet][LIBERATOR].
//! Digivolve: Yellow Lv.6: Cost 4. [Special Digivolution Condition] [Digivolve] While you have
//!   [Arisa Kinosaki], [Chaperomon]: Cost 6.
//! [Effect]
//!   ＜Overclock ([Puppet] Trait)＞
//!   [When Digivolving] You may play 1 level 4 or lower [Puppet] trait Digimon card from your hand
//!     without paying the cost. Then, to 1 of your opponent's Digimon, give -3000 DP until their turn
//!     ends for each of your Digimon.
//!   [All Turns] [Once Per Turn] When any of your other Digimon are deleted, you may activate 1 of
//!     this Digimon's [When Digivolving] effects.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4894, Q5556, Q5557.

use crate::card_query::catalog::bt22_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_042::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_042::PLAY_PICK;
use crate::decision::prompt::catalog::bt22_042::REACTIVATE_GATE;

/// A Lv.4 or lower Digimon card with the [Puppet] trait (the free-play candidate).
fn lv4_puppet(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt22_042::TRAIT_EXACT_1.matches(&d)
}

/// PersistentCtx: whether the controller has [Arisa Kinosaki] in play (the conditional line gate).
fn has_arisa_persistent(c: &PersistentCtx) -> bool {
    c.game.battle(c.controller).any(|i| {
        top_card_def(c.game, c.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::PRINTED_1))
    })
}

/// `[When Digivolving]`: optionally play a Lv≤4 [Puppet] Digimon free, then -3000 DP × your Digimon
/// count to 1 opponent Digimon until their turn ends.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "You may play 1 Lv≤4 [Puppet] Digimon from hand without paying the cost."
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(lv4_puppet))
        .map(|(i, _)| i)
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        if let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            && let Some(&hand_index) = cands.get(pos)
        {
            ops.push(Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: hand_index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    if ops.is_empty() {
        debuff_after_play(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| debuff_after_play(ctx)))
    }
}

fn debuff_after_play(ctx: &Ctx) -> RunResult {
    let count = ctx.all_digimons(Filter::your_digimon()).len() as i32;
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000 * count,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[All Turns][OPT]` `When::OnAnyDeletion` (your OTHER Digimon): re-activate 1 of this Digimon's own
/// `[When Digivolving]` effects.
fn on_other_deleted(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REACTIVATE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me,
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-042",
    name: "ニャブートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(6),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("シャペロモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 6,
        condition: has_arisa_persistent,
    }],
    properties: &[Property::Overclock {
        trait_: "パペット型",
    }],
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
                "[When Digivolving] You may play 1 level 4 or lower [Puppet] trait Digimon card from your hand without paying the cost. Then, to 1 of your opponent's Digimon, give -3000 DP until their turn ends for each of your Digimon.",
                "【進化時】自分の手札から、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、相手のターン終了まで、相手のデジモン1体を自分のデジモン1体ごとに、DP-3000。",
                "【進化時】從我方手牌中，1張擁有「玩偶型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，在對方回合結束前，我方每有1隻數碼寶貝，對方1隻數碼寶貝的DP值-3000。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌。此后，直到对方的回合结束为止，我方的场上每存在1只数码宝贝，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon are deleted, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【お互いのターン】[ターンに1回]他の自分のデジモンが消滅したとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝消滅時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，可以发动此数码宝贝的1个【进化时】效果。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUP: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static SRC6: CardDef = CardDef {
        number: "T-SRC6",
        name: "Source6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn conditional_line_data() {
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        assert_eq!(
            CARD.conditional_digivolve_from[0].from_name,
            Some("シャペロモン")
        );
        assert_eq!(CARD.conditional_digivolve_from[0].cost, 6);
        assert!(CARD.properties.contains(&Property::Overclock {
            trait_: "パペット型"
        }));
    }

    // [When Digivolving]: play a Lv.4 [Puppet] free, then -3000 × your Digimon count.
    #[test]
    fn when_digivolving_play_then_debuff() {
        let reg = Registry::new(vec![&CARD, &PUP, &SRC6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 40;
        // Digivolve Nyabootmon onto a Lv.6 [Puppet] source (fires [When Digivolving]).
        g.players[0].battle.push(inst(1, &["T-SRC6"]));
        g.players[0].hand = vec!["BT22-042".into(), "T-PUP".into()];
        g.players[0].deck = vec!["T-SRC6".into(); 4];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP")),
            "the Lv.4 [Puppet] was played for free"
        );
        // Your Digimon after play: Nyabootmon (iid 1) + Puppetmon = 2 → -6000.
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            20000 - 6000,
            "-3000 × 2 of your Digimon"
        );
    }

    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // self-delete on activation → drives the OnAnyDeletion re-activation.
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        ctx.self_iid
                            .clone()
                            .clone()
                            .into_iter()
                            .map(|iid| crate::OpData::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [All Turns][Once Per Turn] OnAnyDeletion (effect index 1): when another of your Digimon is
    // deleted, Nyabootmon may re-activate its own [When Digivolving] effect.
    #[test]
    fn reactivates_on_other_ally_deleted() {
        let reg = Registry::new(vec![&CARD, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-042"])); // Nyabootmon
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // an ally that self-deletes
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Bool(true), Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        // 1 friendly Digimon (Nyabootmon itself) → -3000.
        assert_eq!(crate::effective_dp(c, &reg, 20), 20000 - 3000);
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source is named right but fails every
    // printed requirement, so the line that got paid can only be this one — and the gate card is on
    // the board, because without it the line is not offered at all.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "シャペロモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static COND_GATE: CardDef = CardDef {
            number: "T-CGATE",
            name: "城之崎有紗",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_GATE, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].battle.push(field(2, "T-CGATE")); // the "while you have …" gate
        g.players[0].hand = vec!["BT22-042".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 6, "the cost-6 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT22-042"),
            "digivolved onto the source"
        );
    }

    // Negative: with the gate the printed text names absent, the line is not offered at all — the
    // same action that completes above now does nothing. Without this, deleting the gate from the
    // card file would leave every test here green.
    #[test]
    fn conditional_line_needs_its_board_gate() {
        static NEG_SRC: CardDef = CardDef {
            number: "T-NSRC",
            name: "シャペロモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static NEG_FILL: CardDef = CardDef {
            number: "T-NFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn neg_field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &NEG_SRC, &NEG_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        // The named source is here; the "[Arisa Kinosaki]" the line requires is NOT.
        g.players[0].battle.push(neg_field(1, "T-NSRC"));
        g.players[0].hand = vec!["BT22-042".into()];
        g.players[0].deck = vec!["T-NFILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no line is offered, so nothing happens"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT22-042"),
            "the hand card stayed put"
        );
    }
}
