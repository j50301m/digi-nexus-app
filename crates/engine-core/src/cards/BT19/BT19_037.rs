//! BT19-037 Taomon ACE（タオモンACE） — Digimon / Yellow / Lv.5 / DP 8000 / play 5 / Ultimate / Data / [Wizard].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!     the cost.)
//!   [On Play] [When Digivolving] If it's your turn, you may use 1 single-color use cost 5 or lower
//!     Option card from your hand without paying the cost. If it's your opponent's, for the turn, give
//!     1 of their Digimon ＜Security A. -1＞ and it can't activate [When Digivolving] effects.
//! [Special Rule] ＜Overflow (-3)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 3 memory.)
//! [Inherited] [When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! [Security] (none)
//! Q&A: Q5536/Q5538 — "can't activate [When Digivolving] effects" stops the [When Digivolving] trigger
//!   from activating (even when another effect tries to activate it). Q5537/Q5540 — the SAME card may
//!   still activate its [When Attacking] effect (and that does NOT count an instance of a combined
//!   [WhenDigi][WhenAtk][OPT] effect). Q5539 — the affected card can't even process the "by" cost half.
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26, BT15-038 template): pick one controller
//!   Digimon meeting a printed line (only the COST is waived) and digivolve it into this card free.
//!
//! - inherited `[When Attacking]` -4000 DP on 1 opponent Digimon for the turn (carrier's self-trigger).
//!
//! References: §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_037::MINUS4000_PICK;
use crate::decision::prompt::catalog::bt19_037::SECA_PICK;
use crate::decision::prompt::catalog::bt19_037::USE_GATE;
use crate::decision::prompt::catalog::bt19_037::USE_PICK;

/// "single-color use cost 5 or lower Option card" — the free-use candidate filter.
fn single_color_option_le5(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && d.option_color_count() == 1
        && ctx
            .option_use_cost(ctx.controller, CardZone::Hand, &d)
            .matches(|cost| cost <= 5)
}

/// "you may use 1 [`single_color_option_le5`] Option from YOUR HAND without paying the cost" — the
/// hand-only twin of `common::gated_free_option_use` (the printed wording is "from your hand", so the
/// under-Tamer storage that the shared helper also scans is deliberately excluded). Empty candidates ⇒
/// silently skipped; otherwise a labeled yes/no gate then a mandatory labeled pick, then `UseOptionFree`.
/// "Without paying the cost" waives only the cost — `option_usable_free` keeps the §4-22 colour gate.
fn use_one_single_color_option_from_hand(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| single_color_option_le5(ctx, d))
                && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&USE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &USE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Hand(hand_index),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `{Hand}[Counter]` ＜Blast Digivolve＞: a controller Digimon digivolves into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT19-037");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing); // declining the sole counter declines the counter itself
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: turn-conditional (not a player choice).
fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        // "If it's your turn, you may use 1 single-color use-cost ≤5 Option from your hand, free."
        return use_one_single_color_option_from_hand(ctx);
    }
    // "If it's your opponent's, for the turn, give 1 of their Digimon ＜Security A. -1＞ and it can't
    // activate [When Digivolving] effects." Mandatory single target (empty board ⇒ skipped).
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECA_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    // This branch only runs on the opponent's turn, so "for the turn" = the current turn = `ThisTurn`.
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::SecurityAttack(-1),
            duration: Duration::ThisTurn,
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::WhenDigivolvingEffects,
            duration: Duration::ThisTurn,
        },
    ]))
}

/// inherited `[When Attacking]`: 1 opponent Digimon gets -4000 DP for the turn.
fn inherited_attacking_minus4000(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS4000_PICK)?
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
    number: "BT19-037",
    name: "タオモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    also_named: &["タオモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】直到回合结束为止，对方1只数码宝贝的DP-4000。\n《溢出<-3>》（若从区域或卡牌的下方，被送到除此以外的场所的场合，则内存值-3）",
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
                "[On Play] [When Digivolving] If it's your turn, you may use 1 single-color use cost 5 or lower Option card from your hand without paying the cost. If it's your opponent's, for the turn, give 1 of their Digimon ＜Security A. -1＞ and it can't activate [When Digivolving] effects.",
                "【登場時】【進化時】自分のターンなら、自分の手札から、1色の使用コスト5以下のオプションカード1枚をコストを支払わずに使用できる。相手のターンなら、ターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、そのデジモンの【進化時】効果は発揮しない。",
                "【登場時】【進化時】若是我方回合，從我方手牌中，1張單一顏色消耗值5以下的行動卡不需耗費消耗值即可使用。若是對方回合，在回合結束前，造成對方1隻數碼寶貝《S攻擊-1》、該數碼寶貝不會發揮【進化時】效果。",
                "【登场时】【进化时】若在我方的回合中，则可以从我方的手牌中，不支付费用使用1张费用不高于5的1色选项卡牌。若在对方的回合中，则直到回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果，且该数码宝贝不发动【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_attacking_minus4000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A single-color yellow Option, use cost 3, whose [Main] draws 1 — the free-use candidate.
    static YOPT3: CardDef = CardDef {
        number: "T-YOPT3",
        name: "Yelloption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_and_ace_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-037"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(crate::test_name_is(&CARD, "タオモン"));
        assert!(crate::test_name_is(&CARD, "タオモンACE"));
    }

    // [When Digivolving] on YOUR turn: with a single-color cost-3 Option in hand, you may use it free
    // (here its [Main] draws 1).
    #[test]
    fn your_turn_uses_single_color_option_free() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &YOPT3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"], false)); // a Yellow Lv.4 (also meets §4-22 colour)
        g.players[0].hand = vec!["BT19-037".into(), "T-YOPT3".into()];
        // deck: §8-1-3 digivolve draw + the Option's [Main] ＜Draw 1＞.
        g.players[0].deck = vec!["T-Y4".into(), "T-Y4".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YOPT3"),
            "the Option was used (now in trash)"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the §8-1-3 draw + the Option's ＜Draw 1＞ emptied the deck"
        );
    }

    // effect[1] [On Play] on YOUR turn: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_your_turn_uses_single_color_option_free() {
        let reg = Registry::new(vec![&CARD, &YOPT3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-037".into(), "T-YOPT3".into()];
        g.players[0].deck = vec!["T-Y4".into()]; // the Option's [Main] ＜Draw 1＞
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YOPT3"),
            "the Option was used (now in trash) via [On Play]"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the Option's ＜Draw 1＞ emptied the deck"
        );
    }

    // effect[3] inherited [When Attacking]: while Taomon ACE is a digivolution card under an attacking
    // carrier, 1 opponent Digimon gets -4000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_opponent() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT19-037", "T-CAR"], false)); // carrier holds Taomon ACE (buried)
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // 11000 DP opponent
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            11000 - 4000,
            "-4000 DP for the turn"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞ on the OPPONENT's turn → [When Digivolving] opp-turn branch:
    // grant the attacker ＜Security A. -1＞ AND `Restriction::WhenDigivolvingEffects`.
    #[test]
    fn opp_turn_blast_grants_seca_minus_and_restriction() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they attack; p0 counters
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"], false)); // p0's blast source
        g.players[0].hand = vec!["BT19-037".into()];
        g.players[0].deck = vec!["T-Y4".into(); 3]; // §8-1-3 draw on the blast digivolve
        g.players[1].battle.push(inst(20, &["T-OPP"], false)); // the attacker (opp Digimon target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        let mut blasted = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) && !blasted => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1])) // the blast source
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20])) // the SecA-1 / restriction target
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT19-037")),
            "the source blast-digivolved into Taomon ACE"
        );
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-1)),
            "the opponent's Digimon gained ＜Security A. -1＞"
        );
        let mods = crate::collect_modifiers(c, &reg, 20);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "it also can't activate [When Digivolving] effects"
        );
    }
}
