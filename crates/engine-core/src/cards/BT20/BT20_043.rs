//! BT20-043 Varodurumon（ヴァロドゥルモン） — Digimon / Green·Yellow (DUAL) / Lv.6 / DP 12000 / play cost 12 / Mega /
//!   Vaccine / [Holy Bird]/[ACCEL].
//! Digivolve: Green·Yellow Lv.5: Cost 4.
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[ACCEL] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if you have a Digimon with the [ACCEL] trait, reduce the play
//!     cost by 5.
//!   [On Play] [When Digivolving] Suspend all of your opponent's Digimon and 1 of your Digimon gets
//!     +3000 DP for the turn. Then, 1 of your Digimon may attack.
//!   [End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon
//!     card with [Chaosmon] in its name in the hand. Then, the DNA digivolved Digimon may attack.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! [Security] (none)
//! Q&A:
//!   Q4361 — the DNA-digivolved Digimon's [When Digivolving] and [When Attacking] effects trigger
//!     simultaneously; the player chooses the activation order.
//!   Q4362 — with 2 copies, the two [End of Your Turn] effects trigger simultaneously; using the 1st
//!     copy's effect to attack means the 2nd copy CANNOT also attack (no new attack declaration during
//!     an attack). Naturally handled: the 2nd resolution's effect attack no-ops while an attack is
//!     in flight / the result already attacked.
//!
//! - DUAL: the printed "Green/Yellow Lv.5 cost 4" requirement is §4-24 OR → TWO single-colour lines
//!   (green Lv.5 cost 4 OR yellow Lv.5 cost 4), NEVER one `&[Green, Yellow]` AND line.
//!
//! - special line "[Digivolve] Lv.5 w/[ACCEL] trait: Cost 3" — a colourless Lv.5 `traits: ["アクセル"]`
//!   line, cost 3.
//!
//! - effect[1]/[2] `[On Play]`+`[When Digivolving]` (one shared body): suspend ALL opponent DIGIMON
//!   (not Tamers — "Digimon"), then 1 of your Digimon gets +3000 DP for the turn (mandatory pick), then
//!   1 of your Digimon may attack (labeled yes/no gate + attacker pick using shared effect legality).
//!
//! References: §16-16, §8-2.

use crate::card_query::catalog::bt20_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_043::GROUP_OTHER_DIGIMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_043::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::bt20_043::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt20_043::DNA_GATE;
use crate::decision::prompt::catalog::bt20_043::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_043::DP_BUFF_PICK;
use crate::decision::prompt::catalog::bt20_043::INHERITED_DEBUFF_PICK;

/// Whether the controller fields a battle-area Digimon with the [ACCEL] trait (the play-cost reducer's
/// "if you have a Digimon with the [ACCEL] trait" condition).
fn has_accel_digimon(ctx: &Ctx) -> bool {
    controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_digimon() && crate::card_query::catalog::bt20_043::TRAIT_EXACT_1.matches(&d)
    })
}

/// `When::WouldBePlayed` (`ActiveAt::Hand`): when THIS card would be played and the controller fields
/// an [ACCEL] Digimon, reduce the play cost by 5.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT20-043" || !has_accel_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

fn able_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: suspend ALL opponent Digimon, give 1 of your Digimon +3000 DP for
/// the turn, then 1 of your Digimon may attack.
fn suspend_all_buff_then_attack(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend all of your opponent's Digimon" (Digimon only, not Tamers).
    let batch_targets = ctx.all_digimons(Filter::opponent_digimon());
    ops.extend(
        Simultaneous::Suspend {
            targets: batch_targets,
        }
        .into_ops(),
    );
    if ops.is_empty() {
        buff_then_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| buff_then_attack(ctx)))
    }
}

fn buff_then_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_BUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        may_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| may_attack(ctx)))
    }
}

fn may_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let attackers = able_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// "a [Chaosmon]-name Digimon card with at least one [DNA Digivolution] requirement" — the EoYT DNA
/// target (alias-aware name; the op re-validates the §8-2 req against the two sources).
fn chaosmon_dna_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && query::NAME_CONTAINS_1.matches(&d)
        && !d.dna().is_empty()
}

/// `[End of Your Turn]`: this Digimon and any of your other Digimon may DNA digivolve into a
/// [Chaosmon]-name card in hand; then the DNA-digivolved Digimon may attack.
fn end_of_turn_dna_then_attack(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Need at least one OTHER friendly Digimon and one [Chaosmon] DNA card in hand to offer anything.
    if ctx
        .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(chaosmon_dna_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Single optional "you may DNA digivolve" → labeled yes/no gate, then the mandatory picks.
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: the hand target + this Digimon (a preselected sole-option slot) + the other.
        let partners: Vec<DnaSourceCand> = ctx
            .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
            .into_iter()
            .map(DnaSourceCand::Field)
            .collect();
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates,
            },
            DnaSourceSlots::Slots {
                slots: [vec![DnaSourceCand::Field(host)], partners],
                headings: [GROUP_THIS_DIGIMON.clone(), GROUP_OTHER_DIGIMON.clone()],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        // "The DNA digivolved Digimon" is the instance the fusion reported; a failed re-validation
        // reports none, and nobody attacks.
        Ok(Outcome::then_sequence(
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }],
            |_ctx, applied| {
                let Some(result_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // the DNA digivolution did not happen — nobody attacks
                };
                // "Then, the DNA digivolved Digimon may attack." — an optional end-of-turn attack (player
                // or a suspended opponent Digimon; the §16-16 turn-end gate is waived).
                Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                    attacker: result_iid,
                    scope: OptionalAttackScope::Any,
                    end_of_turn: true,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[When Attacking][OPT]`: 1 of your opponent's Digimon gets -4000 DP for the turn.
fn inherited_when_attacking_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INHERITED_DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-043",
    name: "ヴァロドゥルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: Green/Yellow Lv.5 cost 4.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[ACCEL] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BIRD, crate::TypeTrait::ACCEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend all of your opponent's Digimon and 1 of your Digimon gets +3000 DP for the turn. Then, 1 of your Digimon may attack.",
                "【登場時】【進化時】相手のデジモン全てをレストさせ、ターン終了まで、自分のデジモン1体をDP+3000。その後、自分のデジモン1体でアタックできる。",
                "【登場時】【進化時】使對方數碼寶貝全數休息，在回合結束前，我方1隻數碼寶貝的DP值+3000。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【登场时】【进化时】将对方的所有数码宝贝转换为休息状态，且直到回合结束为止，我方1只数码宝贝的DP+3000。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon card with [Chaosmon] in its name in the hand. Then, the DNA digivolved Digimon may attack.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札の名称に「カオスモン」を含むデジモンカードにジョグレス進化できる。その後、ジョグレス進化したデジモンでアタックできる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中名稱包含「混沌獸」的數碼寶貝卡。之後，可以使用合體進化的數碼寶貝進行攻擊。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝，合步进化成手牌中的名称中包含“混沌兽”的数码宝贝卡牌。此后，可以用合步进化成的数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if you have a Digimon with the [ACCEL] trait, reduce the play cost by 5.",
                "このカードが登場するとき、特徴に「アクセル」を持つ自分のデジモンがいるなら、支払う登場コスト-5。",
                "這張卡片登場時，若場上存在我方擁有「加速器」特徵的數碼寶貝，耗費登場消耗值-5。",
                "当此卡牌将要登场时，若我方场上存在拥有“ACCEL”特征的数码宝贝，则需支付的登场费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_all_buff_then_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_all_buff_then_attack(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_dna_then_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ACCEL_DIGI: CardDef = CardDef {
        number: "T-ACC",
        name: "Accelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.6 source for the standard digivolve target (not used for play tests).
    static HOST5: CardDef = CardDef {
        number: "T-H5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Chaosmon]-name Lv.7 DNA card: DNA req Green Lv.6 + Yellow Lv.6 cost 0 (for the EoYT test).
    static CHAOSMON: CardDef = CardDef {
        number: "T-CHA",
        name: "カオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: None,
                level: Some(6),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A second Lv.6 friendly Digimon (the OTHER DNA source).
    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // DUAL OR lines + the [ACCEL] special line.
    #[test]
    fn dual_or_lines_and_accel_special() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND requirement"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.cost == 3)
        );
    }

    // play-cost reducer: with an [ACCEL] Digimon on board, playing Varodurumon costs 12 − 5 = 7.
    #[test]
    fn play_cost_reduced_by_5_with_accel() {
        let reg = Registry::new(vec![&CARD, &ACCEL_DIGI, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-043".into()];
        g.players[0].battle.push(inst(1, &["T-ACC"], false)); // an [ACCEL] Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the attack
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        // 10 − (12 − 5) = 3.
        assert_eq!(
            e.committed().memory,
            3,
            "play cost 12 reduced by 5 → paid 7"
        );
    }

    // Without an [ACCEL] Digimon, the full cost 12 is paid (no reduction).
    #[test]
    fn no_reduction_without_accel() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-043".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            e.committed().memory,
            -2,
            "no [ACCEL] → full cost 12 (10 − 12 = -2)"
        );
    }

    // [On Play]: suspend ALL opponent Digimon, +3000 to a chosen own Digimon, decline the attack.
    #[test]
    fn on_play_suspends_all_opp_and_buffs() {
        let reg = Registry::new(vec![&CARD, &FOE, &ACCEL_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-ACC"], false));
        g.players[0].hand = vec!["BT20-043".into()];
        g.players[0].battle.push(inst(1, &["T-FOE"], false)); // own Digimon to buff
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon {
                    options, min: 1, ..
                } if options.contains(&1) => {
                    assert!(e.game().players[1].battle.iter().all(|i| i.suspended));
                    e.answer_choice(Answer::Iids(vec![1])) // buff own Digimon
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 7000);
                    e.answer_choice(Answer::Iids(vec![]))
                } // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.suspended),
            "ALL opponent Digimon suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "own Digimon 4000 + 3000"
        );
    }

    // box2 [When Digivolving] (same body as box1 [On Play]): suspend ALL opponent Digimon, +3000 to
    // a chosen own Digimon, via a real digivolve.
    #[test]
    fn when_digivolving_suspends_all_opp_and_buffs() {
        let reg = Registry::new(vec![&CARD, &HOST5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H5"], false)); // the digivolve source
        g.players[0].hand = vec!["BT20-043".into()];
        g.players[0].deck = vec!["T-H5".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon {
                    options, min: 1, ..
                } if options.contains(&1) => {
                    assert!(e.game().players[1].battle.iter().all(|i| i.suspended));
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 15000);
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.suspended),
            "ALL opponent Digimon suspended"
        );
        // Varodurumon (iid 1, after digivolve) DP 12000 + 3000 = 15000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            15000,
            "Varodurumon 12000 + 3000"
        );
    }

    // Helper: a board-level "your Digimon can't digivolve" rule lock (the BT13-007
    // shape). `dna_cost_core` re-validates against it when `Op::DnaDigivolve` applies, so the
    // granted fusion is a no-op and NO new instance appears.
    static DIGIVOLVE_LOCK: CardDef = CardDef {
        number: "T-DLOCK",
        name: "Lockmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OwnDigivolveWhileBreeding,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };

    // Blocked step 1: the lock makes the granted DNA a no-op, so the op reports no instance and
    // nothing attacks.
    #[test]
    fn a_dna_that_did_not_happen_sends_nobody_to_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &CHAOSMON,
            &GREEN6,
            &HOST5,
            &DIGIVOLVE_LOCK,
            &FOE,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-043"], false));
        g.players[0].battle.push(inst(2, &["T-G6"], false));
        g.players[0].battle.push(inst(3, &["T-DLOCK"], false)); // the digivolve lock
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[0].hand = vec!["T-CHA".into()];
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-CHA",
                    &["BT20-043", "T-G6"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CHA")),
            "the lock held: no fusion happened"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CHA"),
            "the Chaosmon stayed in hand"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "nobody attacked, so no security card was checked"
        );
    }

    // [End of Your Turn]: DNA digivolve self + another Lv.6 into a [Chaosmon] in hand, then it may
    // attack (here a player attack trashing a security card). Revert-proof on the DNA+attack chain.
    #[test]
    fn end_of_turn_dna_into_chaosmon_then_attacks() {
        let reg = Registry::new(vec![&CARD, &CHAOSMON, &GREEN6, &HOST5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // Varodurumon (Lv.6, iid 1) — the [End of Your Turn] source ("This Digimon").
        g.players[0].battle.push(inst(1, &["BT20-043"], false));
        // A second Lv.6 friendly Digimon (the OTHER DNA source).
        g.players[0].battle.push(inst(2, &["T-G6"], false));
        g.players[0].deck = vec!["T-FOE".into()]; // §8-2-3 DNA draw
        g.players[0].hand = vec!["T-CHA".into()]; // the [Chaosmon] DNA card
        // Opponent security so the result's player attack trashes a card (proves the attack fired).
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let sec_before = 2;
        let mut e = Engine::new(g, &reg);
        // Advance to the end of the turn → the [End of Your Turn] box fires.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards { selected, .. } => {
                    e.answer_choice(Answer::Indices(selected))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept DNA + the attack
                // The one DNA window: the hand Chaosmon + self + the OTHER Lv.6.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-CHA",
                    &["BT20-043", "T-G6"],
                )),
                // Effect-attack mode pick: 0 = decline, 1 = player, ≥2 = a suspended Digimon.
                // Pick mode 1 (attack the player → trashes a security card).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // A merged Chaosmon instance exists on p0's board (the two sources fused into the hand card).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CHA")),
            "DNA digivolved into Chaosmon"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-CHA"),
            "the Chaosmon left the hand"
        );
        // The result attacked (security count dropped — the player attack trashed a security card).
        assert!(
            c.players[1].security.len() < sec_before,
            "the DNA-digivolved Digimon attacked"
        );
    }

    // Inherited [When Attacking][OPT] -4000: Varodurumon buried under an attacker debuffs an opponent.
    #[test]
    fn inherited_when_attacking_debuffs_opp() {
        let reg = Registry::new(vec![&CARD, &HOST5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // p0's attacker (9000 Host5mon over a buried Varodurumon → inherited live).
        g.players[0]
            .battle
            .push(inst(1, &["BT20-043", "T-H5"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // opponent Digimon (4000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            0,
            "opponent 4000 − 4000 = 0 for the turn"
        );
    }
}
