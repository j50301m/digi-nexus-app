//! BT17-059 Diaboromon（ディアボロモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Unknown / [Unidentified].
//! Digivolve: Black Lv.5: Cost 4.
//! [Effect] [When Digivolving] By placing 1 [Doomsday Clock] from your hand or trash as this Digimon's
//!     bottom digivolution card, you may play 2 [Diaboromon] Tokens without paying the cost.
//!     (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)
//!   [Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the target of
//!     the attack to 1 of your Digimon with [Diaboromon] in its name.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2813, Q2814, Q2815, §15-7.

use crate::card_query::catalog::bt17_059 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_059::COST_GATE;
use crate::decision::prompt::catalog::bt17_059::COST_PICK;
use crate::decision::prompt::catalog::bt17_059::SWITCH_GATE;
use crate::decision::prompt::catalog::bt17_059::SWITCH_PICK;
use crate::decision::prompt::catalog::bt17_059::TOKEN_GATE;

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: |d| query::NAME_EXACT_1.matches(&d),
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&COST_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        {
            // "you may play 2 Tokens" — a SEPARATE optional gate (Q2813: may decline even after paying).
            if !ctx.pick_yesno_prompt(&TOKEN_GATE)? {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::CreateToken {
                player: p,
                token: "BT2-Diaboromon-Token".into(),
                count: 2,
            }]))
        }
    }),
});

fn on_opponent_attacks(ctx: &ActivationCtx) -> RunResult {
    // "[Opponent's Turn]" — only on the opponent's turn.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "when an opponent's Digimon attacks" — there is an in-flight attack.
    if ctx.game.current_attack().is_none() {
        return Ok(Outcome::Nothing);
    }
    // "1 of YOUR Digimon with [Diaboromon] in its name" (Q2815 — may be unsuspended).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::PRINTED_1))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SWITCH_GATE, |ctx| {
        let Some(new_target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(new_target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-059",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By placing 1 [Doomsday Clock] from your hand or trash as this Digimon's bottom digivolution card, you may play 2 [Diaboromon] Tokens without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【進化時】自分の手札/トラッシュから、「終末のトケイ」1枚をこのデジモンの進化元の下に置くことで、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン2体をコストを支払わずに登場できる。",
                "【進化時】從我方手牌/廢卡區中，將1張「終末之鐘」放置在此數碼寶貝的進化元下面，2隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【进化时】可从我方的手牌/废弃区中，将1张“末日之钟”置于此数码宝贝的进化源最下方，并可以不支付费用登场2只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the target of the attack to 1 of your Digimon with [Diaboromon] in its name.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を名称に「ディアボロモン」を含む自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變為我方1隻名稱包含「超惡魔獸」的數碼寶貝 。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只名称中包含“超恶魔兽”的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_attacks(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DOOMSDAY: CardDef = CardDef {
        number: "T-DDC",
        name: "終末のトケイ",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a [Doomsday Clock] from hand as the bottom → play 2 Diaboromon Tokens.
    #[test]
    fn when_digivolving_places_clock_and_plays_two_tokens() {
        let reg = Registry::new(vec![
            &CARD,
            &DOOMSDAY,
            &SRC5,
            &FILL,
            &crate::cards::card_bt2_diaboromon_token::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv5 source
        g.players[0].hand = vec!["BT17-059".into(), "T-DDC".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-DDC"),
            "the [Doomsday Clock] was placed as the bottom digivolution card"
        );
        let tokens = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token"))
            .count();
        assert_eq!(tokens, 2, "2 Diaboromon Tokens were played");
    }

    // [Opponent's Turn][OPT]: opponent attacks → switch the target to your [Diaboromon]-name Digimon.
    #[test]
    fn opponent_attacks_switches_to_diaboromon() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (Diaboromon's controller is p0)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -8; // p1's turn → memory on p1's side (else the turn would auto-end)
        g.next_iid = 50;
        // p0 has Diaboromon (iid 1) + another Digimon (iid 2) on the field.
        g.players[0].battle.push(inst(1, &["BT17-059"]));
        let mut tgt = inst(2, &["T-S5"]);
        tgt.suspended = true; // §11-2-7-1: a Digimon attack target must be suspended
        g.players[0].battle.push(tgt);
        // p1's attacker attacks p0's iid 2; Diaboromon's box should offer to switch to iid 1.
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        let mut saw_switch_pick = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The switch-target pick (pick_from_iids) is a ChooseDigimon resumed with iids.
                DecisionKind::ChooseDigimon { options, .. } => {
                    saw_switch_pick = true;
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_switch_pick,
            "the [Opponent's Turn] switch offered a pick of the [Diaboromon]-name Digimon"
        );
    }
}
