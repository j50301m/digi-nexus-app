//! EX1-040 MegaKabuterimon（アトラーカブテリモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Insectoid].
//!   Digivolve: Green Lv.4: Cost 3.
//! Effect: [When Attacking] This Digimon can digivolve into a Digimon card with [Insectoid] or
//!         [Ancient Insect] in its traits in your hand for its digivolution cost.
//! Inherited: [Your Turn] When this Digimon deletes an opponent's Digimon in battle and survives,
//!            gain 1 memory.
//! Security: (none)
//!
//! References: Q3226, Q3227, Q3228, Q3229, §14, §8-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_040::DV_GATE;
use crate::decision::prompt::catalog::ex1_040::DV_TARGET_PICK;

/// "a Digimon card with [Insectoid] or [Ancient Insect] in its traits" — both are traits.
fn insectoid_or_ancient(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex1_040::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex1_040::TRAIT_EXACT_2.matches(&d))
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Qualification and this payment are checked on the current board.
    let valid_targets: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 0 },
        insectoid_or_ancient,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if valid_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = valid_targets
            .iter()
            .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DV_TARGET_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = valid_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::ex1_040::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    // [Your Turn]: a blocker can win a battle on the opponent's turn — that does NOT trigger this.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-040",
    name: "アトラーカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon can digivolve into a Digimon card with [Insectoid] or [Ancient Insect] in its traits in your hand for its digivolution cost.",
                "【アタック時】このデジモンは手札の特徴に「昆虫型」か「古代昆虫型」を持つデジモンカードにコストを支払って進化できる。",
                "【攻擊時】此數碼寶貝可以耗費消耗值進化為手牌中擁有「昆蟲型」或「古代昆蟲型」特徵的數碼寶貝卡。",
                "【攻击时】此数码宝贝可以支付费用进化成手牌中拥有“昆虫型”或“古代昆虫型”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon deletes an opponent's Digimon in battle and survives, gain 1 memory.",
                "【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、メモリーを+1する。",
                "【我方回合】此數碼寶貝在對戰中只消滅對方的數碼寶貝時，記憶體+1。",
                "【我方的回合】当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 [Ancient Insect] hand target whose printed line accepts a Lv.5 Green source.
    static HERC: CardDef = CardDef {
        number: "T-HERC",
        name: "Hercmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        attribute: Attribute::Vaccine,
        form: Form::Mega,
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ANCIENT_INSECT],
        ..CardDef::EMPTY
    };
    // A base Lv.4 the attacker sits over (so §14 line-cost is payable + not summoning-sick host).
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A weak opponent defender the inherited box deletes in battle.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A big host carrying MegaKabuterimon in its dvc (for the inherited battle-win test).
    static BIGHOST: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: MegaKabuterimon digivolves into a hand [Ancient Insect] Digimon for its
    // normal line cost.
    #[test]
    fn when_attacking_digivolves_into_hand_insect() {
        let reg = Registry::new(vec![&CARD, &HERC, &BASE, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        let mut atk = inst(1, &["T-BASE", "EX1-040"]);
        atk.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-HERC".into()];
        g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into()]; // §8-1-3 draw
        g.players[1].security = vec!["T-WEAK".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            top.stack(),
            vec!["T-BASE", "EX1-040", "T-HERC"],
            "digivolved into the hand [Ancient Insect] card"
        );
    }

    // Inherited [Your Turn]: deleting an opponent's Digimon in battle and surviving gains 1 memory.
    #[test]
    fn inherited_battle_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BIGHOST, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // p0: attacker = Bigmon over MegaKabuterimon (its inherited box is live), 9000 DP.
        let mut atk = inst(1, &["EX1-040", "T-BIG"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // p1: a weak SUSPENDED defender the attacker deletes.
        let mut def = inst(5, &["T-WEAK"]);
        def.suspended = true;
        g.players[1].battle.push(def);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 5),
            "weak defender deleted in battle"
        );
        assert_eq!(c.memory, 1, "p0 gained 1 memory from the inherited box");
    }
}
