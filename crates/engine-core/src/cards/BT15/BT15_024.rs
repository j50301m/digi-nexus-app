//! BT15-024 Garurumon（ガルルモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / digivolve Blue 2 from Lv.3
//! Traits: Beast · Form Champion · Attribute Vaccine
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Gabumon] in name: Cost 2
//! [Effect]
//!   [When Digivolving] If you have a Tamer with [Matt Ishida] in its name, ＜Draw 1＞. If you don't
//!     have a Tamer with [Matt Ishida] in its name, you may play 1 Tamer card with [Matt Ishida] in
//!     its name from your hand with the play cost reduced by 3.
//! [Inherited] [When Attacking] [Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.)
//! [Security] (none)
//!
//! - digivolve: the printed Blue Lv.3 cost-2 line PLUS the special line `[Digivolve] Lv.3 w/[Gabumon]
//!   in name: Cost 2` (`name: Some("ガブモン")` = §2-3-1-3 contains, `level: 3`, cost 2).
//!
//! - inherited `[When Attacking][OPT]` ＜Draw 1＞.
//!
//! References: §15-1-3.

use crate::card_query::catalog::bt15_024 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_024::PLAY_PICK;

/// "a Tamer with [Matt Ishida] in its name in play" (controller's field).
fn has_matt_ishida(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
            && ctx.matches_name(&inst.iid(), &query::NAME_CONTAINS_1)
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if has_matt_ishida(ctx) {
        // "If you have a Tamer with [Matt Ishida] in its name, ＜Draw 1＞."
        return Ok(Outcome::then_sequence(
            vec![Op::Draw { player: p, n: 1 }],
            |ctx, _| play_matt(ctx),
        ));
    }
    play_matt(ctx)
}

fn play_matt(ctx: &Ctx) -> RunResult {
    if has_matt_ishida(ctx) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // "If you don't … you may play 1 [Matt Ishida] Tamer from your hand with the play cost reduced by 3."
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Tamer && query::NAME_CONTAINS_1.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands
        .iter()
        .map(|&i| ctx.game.own_hand()[i].clone())
        .collect();
    let Some(&pos) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&index) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::PrintedCost { discount: 3 },
        player: p,
        zone: Zone::Hand,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-024",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Gabumon] in name: Cost 2
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("ガブモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】［ターンに1回］≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【攻擊時】［每回合1次］《1抽》（從我方的卡組中抽取1張卡片）",
                "【攻击时】[每回合1次]《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
            ),
        },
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
                "[When Digivolving] If you have a Tamer with [Matt Ishida] in its name, ＜Draw 1＞. If you don't have a Tamer with [Matt Ishida] in its name, you may play 1 Tamer card with [Matt Ishida] in its name from your hand with the play cost reduced by 3.",
                "【進化時】名称に「石田ヤマト」を含む自分のテイマーがいるなら、≪1ドロー≫。名称に「石田ヤマト」を含む自分のテイマーがいないなら、自分の手札から、名称に「石田ヤマト」を含むテイマーカード1枚を支払う登場コスト-3で登場できる。",
                "【進化時】若場上存在我方名稱包含「石田大和」的馴獸師，《1抽》。若場上不存在我方名稱包含「石田大和」的馴獸師，從我方手牌中，1張名稱包含「石田大和」的馴獸師卡耗費登場消耗值-3即可登場。",
                "【进化时】若我方场上存在名称中包含“石田大和”的驯兽师，则《抽1张卡》。若我方场上不存在名称中包含“石田大和”的驯兽师，则可以从我方的手牌中，以需支付的登场费用-3登场1张名称中包含“石田大和”的驯兽师卡牌。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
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

    // Gabumon special digivolve line registered.
    #[test]
    fn special_digivolve_from_gabumon_name() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ガブモン") && r.cost == 2 && r.level == Some(3))
        );
    }

    // [When Digivolving] with a [Matt Ishida] Tamer → ＜Draw 1＞.
    #[test]
    fn digivolving_draws_with_matt() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &MATT, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GABU"])); // source
        g.players[0].battle.push(inst(2, &["T-MATT"])); // Matt Ishida Tamer
        g.players[0].hand = vec!["BT15-024".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Blue") && labels[1].en.contains("Gabumon"))
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::Idle,
            "no decision when drawing with Matt"
        );
        let c = e.committed();
        // hand: −1 (Garurumon left hand) +1 (§8-2-3 digivolution draw) +1 ([When Digivolving] ＜Draw 1＞).
        assert_eq!(
            c.players[0].hand.len(),
            before_hand + 1,
            "drew 1 with Matt present (on top of the digivolution draw)"
        );
    }

    // [When Digivolving] without a [Matt Ishida] Tamer → may play one from hand with −3 cost.
    #[test]
    fn digivolving_plays_matt_tamer_discounted() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &MATT, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GABU"]));
        g.players[0].hand = vec!["BT15-024".into(), "T-MATT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Digivolve into Garurumon (Blue Lv.3 line, cost 2): memory 8 → 6.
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
            if labels.len() == 2 && labels[0].en.contains("Blue") && labels[1].en.contains("Gabumon"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MATT")),
            "the Matt Ishida Tamer was played"
        );
        // digivolve cost 2 (8→6), then Tamer play cost 4 − 3 = 1 (6→5).
        assert_eq!(
            crate::memory_from(c, 0),
            5,
            "Tamer cost 1 after the −3 discount"
        );
    }

    static OPP: CardDef = CardDef {
        number: "T-OPP24",
        name: "Oppmon24",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST24",
        name: "Hostmon24",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Inherited [When Attacking][OPT]: attacking draws 1. Garurumon must be BURIED under a top card
    // for the inherited box to be live.
    #[test]
    fn inherited_attacking_draws_one() {
        let reg = Registry::new(vec![&CARD, &OPP, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-024", "T-HOST24"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP24"]));
        g.players[1].battle[0].suspended = true; // §11-2-7-1: the attack target must be suspended
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "the inherited [When Attacking] box drew 1"
        );
    }
}
