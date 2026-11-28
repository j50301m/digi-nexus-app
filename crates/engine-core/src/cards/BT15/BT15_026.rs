//! BT15-026 WereGarurumon ACE（ワーガルルモンACE） — Digimon / Blue / Lv.5 / DP 7000 / play 4 / digivolve Blue 3 from Lv.4
//! Traits: Beastkin · Form Ultimate · Attribute Vaccine
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Garurumon] in name: Cost 3
//! [Effect]
//!   {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play] [When Digivolving] ＜Draw 1＞. Then, if you have 5 or more cards in your hand, trash 1
//!     card in your hand.
//!   [All Turns] [Once Per Turn] When one of your Digimon's effects adds cards to your hand, 1 of your
//!     opponent's Digimon or Tamers can't suspend until the end of their turn.
//! [Special Rule] ＜Overflow (-3)＞ (As this card moves from the battle area or under a card to another
//!   area, lose 3 memory.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2507 — the [On Play]/[When Digivolving] draw-then-trash nets the same hand size before/after
//!   (drew 1, trashed 1), yet that DRAW still counts as "an effect adds cards to your hand", so the
//!   `[All Turns]` box DOES fire (an op that adds a card fires the trigger, regardless of a later
//!   trash, like the `OpponentCardAddedToHand` net-zero rule).
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_026::CANT_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt15_026::DRAW_TRASH_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT15-026");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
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

fn draw_then_maybe_trash(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            // "Then, if you have 5 or more cards in your hand, trash 1." Q2507: the draw counts
            // even though the trash nets the hand back to the same size.
            if ctx.game.hand_len(ctx.controller) < 5 {
                return Ok(Outcome::Nothing);
            }
            let pick = ctx
                .pick_from_cards_prompt(hand, 1, 1, &DRAW_TRASH_PICK)?
                .first()
                .copied()
                .unwrap_or(0);
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: vec![pick],
            }]))
        },
    ))
}

/// The opponent's battle-area Digimon AND Tamers (the `Restrict` candidate set). Tamers have no
/// `Filter` constructor, so build the iid list by hand (the BT12-083 idiom).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let mut targets: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
    let opp = 1 - ctx.controller;
    {
        targets.extend(
            ctx.game
                .battle(opp)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid()),
        );
    }
    targets
}

fn all_turns_cant_suspend(ctx: &Ctx) -> RunResult {
    let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When ONE OF YOUR Digimon's effects adds cards to YOUR hand" — own side only. (The engine's
    // `CardAddedToHand` only fires for EFFECT-driven adds, never the rule draw, Q1658.)
    if player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let targets = opponent_digimon_or_tamers(ctx);
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(targets, 1, 1, &CANT_SUSPEND_PICK)?
            .first()
        {
            Some(victim) => Outcome::Sequence(vec![Op::Restrict {
                iid: victim.clone(),
                restriction: Restriction::Suspend,
                duration: Duration::UntilNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-026",
    name: "ワーガルルモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Garurumon] in name: Cost 3
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "WereGarurumon" too.
    also_named: &["ワーガルルモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜Draw 1＞. Then, if you have 5 or more cards in your hand, trash 1 card in your hand.",
                "【登場時】【進化時】≪1ドロー≫。その後、自分の手札が5枚以上なら、自分の手札を1枚破棄する。",
                "【登場時】【進化時】《1抽》。之後，若我方手牌有5張以上，廢除我方手牌1張。",
                "【登场时】【进化时】《抽1张卡》。此后，若我方持有5张或更多手牌，则丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your Digimon's effects adds cards to your hand, 1 of your opponent's Digimon or Tamers can't suspend until the end of their turn.",
                "【お互いのターン】［ターンに1回］自分のデジモンの効果で自分の手札が増えたとき、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【雙方回合】［每回合1次］因為我方數碼寶貝的效果增加我方手牌時，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【双方的回合】[每回合1次]当我方手牌因我方数码宝贝的效果而增加时，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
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
                run: |ctx| draw_then_maybe_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_then_maybe_trash(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| all_turns_cant_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARURUMON4: CardDef = CardDef {
        number: "T-GARU4",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_alias_and_special_line() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-026"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve),
            "＜Blast Digivolve＞"
        );
        assert!(crate::test_name_is(&CARD, "ワーガルルモン"));
        assert!(crate::test_name_is(&CARD, "ワーガルルモンACE"));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ガルルモン") && r.cost == 3 && r.level == Some(4))
        );
    }

    // [When Digivolving]: digivolve, draw 1; with 5+ cards after, trash 1. The draw fires the
    // [All Turns] box → a Tamer target gets the can't-suspend restriction (Q2507 + Tamer-as-target).
    #[test]
    fn digivolving_draws_and_all_turns_restricts_tamer() {
        let reg = Registry::new(vec![&CARD, &GARURUMON4, &OPP_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GARU4"])); // a [Garurumon] Lv.4 source
        // Hand after digivolving (BT15-026 leaves the hand) = 5 fillers; draw 1 → 6 ≥ 5 → trash 1.
        g.players[0].hand = vec![
            "BT15-026".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OTAM"])); // an opponent Tamer (Restrict target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Blue") && labels[1].en.contains("Garurumon"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let mut cant_suspend_opts: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The [All Turns] can't-suspend pick (offers the Tamer iid 20).
                    cant_suspend_opts = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash 1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // The Tamer was offered AND received the Suspend restriction.
        assert!(
            cant_suspend_opts.as_ref().is_some_and(|o| o.contains(&20)),
            "the opponent Tamer is a valid target"
        );
        let c = e.committed();
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the opp Tamer");
        assert!(
            tamer
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the Tamer can't-suspend restriction landed (Tamer is a valid Op::Restrict target)"
        );
    }

    // [On Play]: draw 1; with 5+ cards after, trash 1. The draw fires the [All Turns] box.
    #[test]
    fn on_play_draws_and_all_turns_restricts_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        // Hand after WereGarurumon ACE leaves = 5 fillers; draw 1 → 6 ≥ 5 → trash 1.
        g.players[0].hand = vec![
            "BT15-026".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OTAM"])); // an opponent Tamer (Restrict target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut cant_suspend_opts: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    cant_suspend_opts = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            cant_suspend_opts.as_ref().is_some_and(|o| o.contains(&20)),
            "the opponent Tamer is a valid target"
        );
        let c = e.committed();
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the opp Tamer");
        assert!(
            tamer
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the Tamer can't-suspend restriction landed"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a legal blast source digivolves into this card for free.
    #[test]
    fn hand_counter_blast_digivolve() {
        let reg = Registry::new(vec![&CARD, &GARURUMON4, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → counter window opens when they attack
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GARU4"])); // the blast source (Lv.4 [Garurumon])
        g.players[0].hand = vec!["BT15-026".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { labels, .. }
                    if e.decision().unwrap().prompt.intent == PickIntent::DigivolveCost =>
                {
                    let selected = labels
                        .iter()
                        .position(|label| label.en.contains("Blue"))
                        .expect("the original printed condition is offered");
                    e.answer_choice(Answer::Number(selected as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // blast source = iid 1
                }
                // After the blast, the [When Digivolving] ＜Draw 1＞ → [All Turns] cant-suspend pick
                // targets the opponent (iid 20).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // draw-then-trash (if hand ≥5)
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-026")),
            "blast-digivolved into WereGarurumon ACE"
        );
    }

    // §15-1-6 / §3-1-2-2-1 (A−): "if you have 5 or more cards in your hand" is read on the hand the
    // draw produced, not on a hand predicted from the deck top. Four in hand + a stocked deck: the
    // condition must be false until the draw has actually happened.
    #[test]
    fn the_five_card_test_reads_the_real_hand_not_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec!["T-FILL".into(); 4];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT15-026".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            draw_then_maybe_trash(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-test shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "4 cards in hand is not 5 — the card the draw will take is not counted early"
        );
    }
}
