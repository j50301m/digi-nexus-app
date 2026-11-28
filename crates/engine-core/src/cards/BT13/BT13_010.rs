//! BT13-010 Biyomon（ピヨモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / digivolve Red 0 from Lv.2
//! Traits: Bird · Form Rookie · Attribute Vaccine
//! [Effect] [On Play] If played by an effect, by returning 1 of your [Kristy Damon]s to the hand,
//!   this Digimon may digivolve into [Garudamon] in the hand, ignoring its digivolution requirements
//!   and without paying the cost.
//! [Inherited] [On Deletion] ＜Draw 1＞ (Draw 1 card from your deck.)
//! [Security] (none)
//!
//! References: Q2269.

use crate::card_query::catalog::bt13_010 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_010::RETURN_GATE;
use crate::decision::prompt::catalog::bt13_010::RETURN_PICK;
use crate::decision::prompt::catalog::bt13_010::TARGET_PICK;

const ON_PLAY_BY_EFFECT_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToHand {
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // "If played by an effect" — fire only when THIS Digimon was the one played by an effect.
            if !ctx
                .event
                .effect_plays()
                .any(|play| play.iid == me && play.player == ctx.controller)
            {
                return Vec::new();
            }
            let p = ctx.controller;
            // The §15-7 cost: return 1 of your [Kristy Damon]s to hand. Q2269: offered even with no Garudamon.
            // `Filter` is Digimon-only (excludes Tamers), so scan the controller's battle area directly.
            let kristy: Vec<Iid> = ctx
                .game
                .battle(p)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid())
                        .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_EXACT_1))
                })
                .map(|i| i.iid())
                .collect();
            if kristy.is_empty() {
                return Vec::new(); // optional "you may" (the cost is the gate)
            }
            kristy
        },
        prompt: &RETURN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // "this Digimon may digivolve into [Garudamon] in the hand, ignoring reqs, without
        // paying cost." (Q2269: if no Garudamon is in hand, only the cost happened.) The hand
        // is the one the returned Tamer joined.
        let garu = ctx.effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt13_010::IGNORE_ALL.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| query::NAME_EXACT_GARUDAMON.matches(&d),
        );
        if garu.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = garu
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &TARGET_PICK)?
            .first()
            .and_then(|&pos| garu.get(pos))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt13_010::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT13-010",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Draw 1＞ (Draw 1 card from your deck.)",
                "【消滅時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【消滅時】《1抽》（從我方的卡組中抽取1張卡片）",
                "【消灭时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If played by an effect, by returning 1 of your [Kristy Damon]s to the hand, this Digimon may digivolve into [Garudamon] in the hand, ignoring its digivolution requirements and without paying the cost.",
                "【登場時】効果で登場していたなら、自分の「大門知香」1体を手札に戻すことで、このデジモンを手札の「ガルダモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【登場時】若因效果登場，將我方1隻「大門知香」放回手牌，此數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「伽樓達獸」。",
                "【登场时】若是通过效果登场，则可将我方场上的1张“大门知香”放回到手牌中，并可以不支付费用将此数码宝贝无视进化条件进化成手牌中的“伽楼达兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedByEffect,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_BY_EFFECT_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KRISTY: CardDef = CardDef {
        number: "T-KRIS",
        name: "大門知香",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GARU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A test-only Option that plays the first Digimon in trash via an effect (to trigger WhenPlayedByEffect).
    fn summon(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        match ctx.game.trash(p).iter().position(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
        }) {
            Some(i) => Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlayCardFromZone {
                    player: p,
                    zone: Zone::Trash,
                    index: i,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                },
            ])),
            None => Ok(crate::OutcomeData::Nothing),
        }
    }
    static SUMMON: CardDef = CardDef {
        number: "T-SUM",
        name: "Summoner",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| summon(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Played by an effect with a [Kristy Damon] on field + [Garudamon] in hand → digivolve into it free.
    #[test]
    fn played_by_effect_returns_kristy_and_digivolves_into_garudamon() {
        let reg = Registry::new(vec![&CARD, &KRISTY, &GARU, &SUMMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-KRIS"])); // a [Kristy Damon] to return
        g.players[0].hand = vec!["T-SUM".into(), "T-GARU".into()];
        g.players[0].trash = vec!["BT13-010".into()]; // Biyomon to be played by the Summoner
        g.players[0].deck = vec!["T-GARU".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // return Kristy
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // Garudamon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Kristy returned to hand; Biyomon digivolved into Garudamon (the played Biyomon's stack top).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-KRIS"),
            "Kristy returned to hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GARU")
                    && i.stack().contains(&"BT13-010".to_string())),
            "Biyomon digivolved into Garudamon free"
        );
    }

    // A normal play-from-hand does NOT fire the [On Play] (it is gated "if played by an effect").
    #[test]
    fn normal_play_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &KRISTY, &GARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-KRIS"]));
        g.players[0].hand = vec!["BT13-010".into(), "T-GARU".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        // Kristy still on the field (no return), Biyomon a plain Lv.3 (no digivolve).
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Kristy not returned"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT13-010".to_string()]),
            "Biyomon entered as a plain Lv.3 (no [On Play] from a normal play)"
        );
    }

    // Inherited [On Deletion] (box #1): Biyomon buried under a top card that dies in battle —
    // ＜Draw 1＞ fires for the controller.
    #[test]
    fn inherited_on_deletion_draws_one() {
        static TOP: CardDef = CardDef {
            number: "T-TOP10",
            name: "T-TOP10",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static BIG: CardDef = CardDef {
            number: "T-BIG10",
            name: "T-BIG10",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 is the attacker
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 50;
        let mut host = inst(1, &["BT13-010", "T-TOP10"]);
        host.suspended = true; // must be rested to be a legal attack target
        g.players[0].battle.push(host);
        g.players[0].deck = vec!["T-TOP10".into()];
        g.players[1].battle.push(inst(20, &["T-BIG10"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host was deleted in battle"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TOP10"),
            "＜Draw 1＞ fired for the controller"
        );
    }
}
