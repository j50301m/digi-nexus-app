//! BT20-036 BanchoLeomon（バンチョーレオモン） — Digimon / Yellow·Black (DUAL) / Lv.6 / DP 12000 / play cost 12 / Mega /
//!   Vaccine / [Beastkin]/[Boss]/[ACCEL].
//! Digivolve: Yellow Lv.5: Cost 4 / Black Lv.5: Cost 4 (the printed "Yellow/Black" cost-area
//!   requirement, §4-24 — two single-colour OR lines, NEVER one `&[Yellow,Black]` AND line).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[ACCEL] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if you have a Digimon with the [ACCEL] trait, reduce the play cost
//!     by 5.
//!   [On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, 1 of their
//!     Digimon gets -5000 DP until the end of their turn.
//!   [End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon card
//!     with [Chaosmon] in its name in the hand. Then, the DNA digivolved Digimon may attack.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the
//!     attack target to this Digimon.
//! [Security] (none)
//! Q&A: Q4345 — after the [End of Your Turn] DNA digivolve + attack, the result's [When Digivolving] and
//!   [When Attacking] effects trigger simultaneously (the player chooses the order). Q4346 — with 2
//!   copies, only the 1st [End of Your Turn] can attack (no new attack declaration mid-attack).
//!
//! - DUAL: yellow·black identity AND a Yellow/Black Lv.5 cost-4 digivolve line → two single-colour OR
//!   lines (NEVER `colors:&[Yellow,Black]`). PLUS the colourless Lv.5 `traits:["アクセル"]` cost-3 line.
//!
//! References: §15-7.

use crate::card_query::catalog::bt20_036 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_036::GROUP_OTHER_DIGIMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_036::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::bt20_036::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt20_036::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt20_036::DNA_GATE;
use crate::decision::prompt::catalog::bt20_036::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_036::REDIRECT_GATE;

/// Whether any of `ctx.controller`'s FIELD Digimon has the [ACCEL] trait.
fn has_accel_digimon(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
            d.is_digimon() && crate::card_query::catalog::bt20_036::TRAIT_EXACT_1.matches(&d)
        })
    })
}

/// `When::WouldBePlayed`: if you have an [ACCEL] Digimon, reduce the play cost by 5 (automatic).
fn would_be_played(ctx: &Ctx) -> RunResult {
    if !has_accel_digimon(ctx) {
        return Ok(Outcome::Nothing); // pay full cost
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 2＞ 1 opponent Digimon, then 1 (a fresh pick) gets
/// -5000 DP until the end of their turn.
fn play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
        ops.push(Op::DeDigivolve { iid, max: 2 });
    }
    if ops.is_empty() {
        debuff(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| debuff(ctx)))
    }
}

fn debuff(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: -5000,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// "a Digimon card with [Chaosmon] in its name" that can be DNA digivolved into.
fn chaosmon_dna_hand_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && query::NAME_CONTAINS_1.matches(&d)
}

/// `[End of Your Turn]`: THIS Digimon + 1 OTHER of your Digimon may DNA digivolve into a [Chaosmon]-name
/// hand card; then the DNA result may attack.
fn end_of_your_turn_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Need at least one OTHER of your Digimon + a [Chaosmon]-name DNA-capable hand card.
    if ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me.clone())))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(chaosmon_dna_hand_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // "This Digimon AND any of your other Digimon" → ONE window: the hand target + self (a
        // preselected sole-option slot) + the other.
        let partners: Vec<DnaSourceCand> = ctx
            .all_digimons(Filter::your_digimon().exclude(Some(me.clone())))
            .into_iter()
            .map(DnaSourceCand::Field)
            .collect();
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
            },
            DnaSourceSlots::Slots {
                slots: [vec![DnaSourceCand::Field(me)], partners],
                headings: [GROUP_THIS_DIGIMON.clone(), GROUP_OTHER_DIGIMON.clone()],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        // "The DNA digivolved Digimon" is the instance the fusion reported; a re-validation that fails
        // reports none, and nobody attacks.
        Ok(Outcome::then_sequence(
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }],
            |_, applied| {
                let Some(result_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // the DNA digivolution did not happen — nobody attacks
                };
                // "Then, the DNA digivolved Digimon may attack."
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

/// inherited `[Opponent's Turn][OPT]` `When::WhenOpponentAttacks`: redirect the opponent's attack to
/// THIS Digimon (the carrier).
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-036",
    name: "バンチョーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // DUAL printed "Yellow/Black Lv.5 cost 4" → two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[ACCEL] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::BOSS,
        crate::TypeTrait::ACCEL,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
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
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, 1 of their Digimon gets -5000 DP until the end of their turn.",
                "【登場時】【進化時】相手のデジモン1体を≪退化2≫。その後、相手のターン終了まで、相手のデジモン1体をDP-5000。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化2》。之後，在對方回合結束前，對方1隻數碼寶貝的DP值-5000。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化2》。此后，直到对方的回合结束为止，对方1只数码宝贝的DP-5000。",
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
                run: |ctx| would_be_played(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn_dna(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yel5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An [ACCEL] field Digimon (for the WouldBePlayed reduction).
    static ACCELMON: CardDef = CardDef {
        number: "T-AC",
        name: "Accelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH digivolution cards (so ＜De-Digivolve 2＞ has cards to trash). DP 8000 so
    // that after the −5000 DP debuff it sits at 3000 — still ABOVE 0, i.e. it survives the §17-1-3-1
    // 0-DP rule check (a 5000-DP body would drop to exactly 0 and be deleted, hiding the debuff).
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_are_single_colour_plus_accel_special() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.cost == 3)
        );
    }

    // WouldBePlayed: with an [ACCEL] field Digimon, play cost 12 − 5 = 7.
    #[test]
    fn would_be_played_reduces_5_with_accel() {
        let reg = Registry::new(vec![&CARD, &ACCELMON, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-036".into()];
        g.players[0].battle.push(inst(1, &["T-AC"])); // an [ACCEL] Digimon → −5
        g.players[1].battle.push(inst(10, &["T-OB"])); // a De-Digivolve target (no dvc → harmless)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-036")),
            "BanchoLeomon entered the field"
        );
        // 10 − (12 − 5) = 3.
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "play cost reduced by 5 (12 → 7; 10 → 3)"
        );
    }

    // De-Digivolve removes top cards, then choose the DP target.
    #[test]
    fn when_digivolving_dedigivolves_before_debuff_pick() {
        let reg = Registry::new(vec![&CARD, &YEL5, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y5"])); // a yellow Lv.5 source (no [ACCEL] → no reduction)
        g.players[0].hand = vec!["BT20-036".into()];
        g.players[0].deck = vec!["T-Y5".into()]; // §8-1-3 draw
        // opp 10: a 3-high stack (Lv.6 over two Lv.4) so ＜De-Digivolve 2＞ trashes 2 cards.
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OB", "T-OT"]));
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
                DecisionKind::ChooseDigimon { .. } => {
                    if e.decision().expect("decision").prompt.label.as_ref() == Some(&DEBUFF_PICK) {
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .expect("target")
                                .stack(),
                            vec!["T-OB"]
                        );
                        assert_eq!(e.game().players[1].trash.len(), 2);
                        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 8000);
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "＜De-Digivolve 2＞ removed 2 top cards (3 → 1)"
        );
        // After De-Digivolve, the top is the Lv.4 OppBase (8000); −5000 → 3000 (alive, debuff applied).
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "the -5000 DP debuff applied (8000 → 3000)"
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

    // Blocked step 1: the fusion is re-validated when the op applies and the lock stops it, so
    // the op reports no instance. "The DNA digivolved Digimon" is nobody and nothing attacks.
    #[test]
    fn a_dna_that_did_not_happen_sends_nobody_to_attack() {
        static CHAOS: CardDef = CardDef {
            number: "T-CHA",
            name: "カオスモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Black],
            level: CardNumber::new(7),
            dp: CardNumber::new(14000),
            play_cost: CardNumber::new(14),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: None,
                    level: Some(6),
                },
                right: DnaSourceSpec {
                    color: None,
                    level: Some(5),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YEL5, &CHAOS, &OPP_BASE, &DIGIVOLVE_LOCK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT20-036"]));
        g.players[0].battle.push(inst(2, &["T-Y5"]));
        g.players[0].battle.push(inst(3, &["T-DLOCK"])); // the digivolve lock
        g.players[0].hand = vec!["T-CHA".into()];
        g.players[0].deck = vec!["T-Y5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OB"]));
        g.players[1].security = vec!["T-OB".into(), "T-OB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-CHA",
                    &["BT20-036", "T-Y5"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // attack the player
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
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
            c.players[0].battle.iter().any(|i| i.iid == 1)
                && c.players[0].battle.iter().any(|i| i.iid == 2),
            "both would-be sources are still on the board"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "nobody attacked, so no security card was checked"
        );
    }

    // [End of Your Turn]: DNA digivolve this BanchoLeomon + another Digimon into a [Chaosmon] in hand,
    // then the result may attack.
    #[test]
    fn end_of_turn_dna_into_chaosmon_then_attacks() {
        static CHAOS: CardDef = CardDef {
            number: "T-CHA",
            name: "カオスモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Black],
            level: CardNumber::new(7),
            dp: CardNumber::new(14000),
            play_cost: CardNumber::new(14),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: None,
                    level: Some(6),
                },
                right: DnaSourceSpec {
                    color: None,
                    level: Some(5),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YEL5, &CHAOS, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn] = the controller's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        // BanchoLeomon (Lv.6, iid 1) + another Digimon (Lv.5, iid 2) — the two DNA sources.
        g.players[0].battle.push(inst(1, &["BT20-036"]));
        g.players[0].battle.push(inst(2, &["T-Y5"]));
        g.players[0].hand = vec!["T-CHA".into()]; // the [Chaosmon] DNA target
        g.players[0].deck = vec!["T-Y5".into(); 3]; // §8-2-3 DNA draw + §8-1-3 end-of-turn draw fodder
        g.players[1].battle.push(inst(10, &["T-OB"])); // an opponent Digimon to attack
        // `Action::Pass` advances through the turn-end, firing BanchoLeomon's [End of Your Turn] box.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut attack_offers = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the DNA gate
                // The one DNA window: the hand [Chaosmon] + self + the OTHER source.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-CHA",
                    &["BT20-036", "T-Y5"],
                )),
                DecisionKind::ChooseMode { .. } => {
                    attack_offers += 1;
                    e.answer_choice(Answer::Number(0)) // decline the may-attack
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            attack_offers, 1,
            "the may-attack was offered for the DNA result the fusion reported"
        );
        // The DNA result [Chaosmon] sits on the field; both sources are gone (fused under it).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CHA")),
            "DNA digivolved into [Chaosmon]"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "BanchoLeomon became a DNA source"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon became a DNA source"
        );
    }

    // box4 inherited [Opponent's Turn][OPT]: redirect the opponent's attack to THIS Digimon (the
    // carrier). `ActiveAt::Inherited` boxes are dormant while the card is the top of its own stack, so
    // bury BanchoLeomon under a carrier.
    #[test]
    fn inherited_redirects_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &YEL5, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-036", "T-Y5"]));
        let mut atk = inst(10, &["T-OT"]);
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw, "the redirect gate was offered");
        let c = e.committed();
        // The 11000 attacker vs the 7000 carrier (Y5): the carrier is deleted (redirect worked).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attack was redirected to this Digimon"
        );
    }
}
