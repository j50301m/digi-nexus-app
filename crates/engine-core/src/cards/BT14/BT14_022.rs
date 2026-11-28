//! BT14-022 Gesomon（ゲソモン） — Digimon / Blue / Lv.4 / DP 4000 / play 4 / digivolve Blue 2 from Lv.3
//! Traits: Mollusk · Form Champion · Attribute Virus
//! [Effect] [When Attacking] Trash any 1 digivolution card of 1 of your opponent's Digimon. Then,
//!   return 1 of your opponent's level 5 or lower Digimon with no digivolution cards to the hand.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §15-1-2, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_022::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt14_022::TRASH_PICK;
use crate::decision::prompt::catalog::bt14_022::TRASH_WHICH;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) Trash any 1 digivolution card of a chosen opponent Digimon.
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)?
        && let Some(inst) = ctx.game.instance(&target)
    {
        let under: Vec<(usize, CardId)> = inst
            .under_cards_with_ids(ctx.registry)
            .map(|(pos, source_id, _d)| (pos, source_id.to_string()))
            .collect();
        if !under.is_empty()
            && let Some(stack_index) = ctx
                .choose_under_cards_where_prompt(&target, |_| true, 1, 1, &TRASH_WHICH)?
                .first()
                .cloned()
        {
            ops.push(Op::TrashDigivolutionAt {
                iid: target,
                stack_indices: vec![stack_index],
                count: None,
            });
        }
    }
    // (2) Step two runs on the board the trash really left behind.
    if ops.is_empty() {
        return bounce_no_dv_le5(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        bounce_no_dv_le5(ctx)
    }))
}

/// "Then, return 1 of your opponent's level 5 or lower Digimon with no digivolution cards to the
/// hand" — the count is read after the trash, so the host it just emptied qualifies.
fn bounce_no_dv_le5(ctx: &Ctx) -> RunResult {
    let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_level(5)
            .max_digivolution_cards(0),
        false,
        &BOUNCE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: victim }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-022",
    name: "ゲソモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    effect_texts: &[EffectText {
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
            "[When Attacking] Trash any 1 digivolution card of 1 of your opponent's Digimon. Then, return 1 of your opponent's level 5 or lower Digimon with no digivolution cards to the hand.",
            "【アタック時】相手のデジモン1体の進化元を選んで1枚破棄する。その後、進化元を持たないLv.5以下の相手のデジモン1体を手札に戻す。",
            "【攻擊時】選擇並廢除1張對方1隻數碼寶貝的進化元卡。之後，將對方1隻未持有進化元Lv.5以下的數碼寶貝放回手牌。",
            "【攻击时】选择并丢弃对方1只数码宝贝的1张进化源。此后，将对方1只没有进化源且等级不高于Lv.5的数码宝贝放回到其手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BARE3: CardDef = CardDef {
        number: "T-BARE",
        name: "Baremon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: trash a chosen dv-card, then bounce a Lv.≤5 no-dv-card opponent Digimon.
    #[test]
    fn attacking_trashes_dv_then_bounces_no_dv_le5() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER, &BARE3, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-022"])); // the attacker
        g.players[1].battle.push(inst(20, &["T-UND", "T-OTOP"])); // has 1 dv-card (trash target)
        g.players[1].battle.push(inst(21, &["T-BARE"])); // Lv.3 no dv-cards (bounce target)
        g.players[1].security = vec![SecCard::down("T-LOW".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    // 1st pick = trash target (iid 20); 2nd pick = bounce target (iid 21).
                    let t = if digimon_picks == 1 { 20 } else { 21 };
                    e.answer_choice(Answer::Iids(vec![t]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let trashed = c.players[1].battle.iter().find(|i| i.iid == 20).unwrap();
        assert_eq!(
            trashed.stack(),
            vec!["T-OTOP".to_string()],
            "the dv-card was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the no-dv Lv.3 was bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-BARE"),
            "bounced to hand"
        );
    }

    // The "Then" reads the POST-trash board: the opponent's only Digimon is the one step one just
    // stripped to zero digivolution cards, and it IS the bounce candidate (§15-8-3-7).
    #[test]
    fn then_bounces_the_digimon_its_own_trash_emptied() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER, &BARE3, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-022"]));
        // The opponent's ONLY Digimon: Lv.5 top with exactly 1 digivolution card.
        g.players[1].battle.push(inst(20, &["T-UND", "T-OTOP"]));
        g.players[1].security = vec![SecCard::down("T-LOW".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut bounce_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_bounce = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == BOUNCE_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_bounce {
                        bounce_offered = true;
                        assert_eq!(options, vec![20], "the just-emptied host is the candidate");
                    }
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(bounce_offered, "the Then clause asked for a bounce target");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Digimon the trash emptied was returned to hand"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-OTOP"));
    }
}
