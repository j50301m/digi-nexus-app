//! BT6-054 AncientTroymon（エンシェントトロイアモン） — Green Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Ancient Plant]/[Ten Warriors], Data.
//! Digivolve: Green Lv.5: Cost 5.
//! Effect: [Opponent's Turn] When an opponent's Digimon attacks, suspend up to 2 of their Digimon
//!         without ＜Blocker＞.
//!         [On Deletion] You may play 1 green level 4 or lower Digimon card with Hybrid in its form
//!         from your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// "a green level 4 or lower Digimon card with [Hybrid] in its form" — the [On Deletion] play filter.
fn green_le4_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt6_054::TRAIT_EXACT_1.matches(&d)
}

use crate::decision::prompt::catalog::bt6_054::PLAY_GATE;
use crate::decision::prompt::catalog::bt6_054::SUSPEND_PICK;

fn when_opponent_attacks(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    // The opponent's (attacker-side) Digimon WITHOUT ＜Blocker＞.
    let candidates: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| !ctx.has_keyword(iid, Property::Blocker))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let chosen = ctx.pick_from_iids_prompt(candidates, 0, 2, &SUSPEND_PICK)?; // up to 2, mass pick
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::Suspend { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-054",
    name: "エンシェントトロイアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_PLANT,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 green level 4 or lower Digimon card with Hybrid in its form from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ緑のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵的綠色Lv.4以下數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的绿色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Digimon attacks, suspend up to 2 of their Digimon without ＜Blocker＞.",
                "【相手のターン】相手のデジモンがアタックしたとき、≪ブロッカー≫を持たない相手のデジモン2体までをレストさせる。",
                "【對方回合】對方的數碼寶貝攻擊時，使對方至多2隻未持有《格擋》數碼寶貝休息。",
                "【对方的回合】当对方的数码宝贝进行攻击时，将对方最多2只没有《阻挡者》效果的数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_opponent_attacks(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(ctx, &[Zone::Hand], green_le4_hybrid, &PLAY_GATE)
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLOCK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static HAND_HYB: CardDef = CardDef {
        number: "T-HHYB",
        name: "グロットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    // Colourless test Option so §4-22 imposes no field-colour requirement (the BT4-091 idiom) —
    // p0 has no field Digimon here, so a coloured Use requirement would block the whole action.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Opponent's Turn]: when an opponent Digimon attacks, suspend up to 2 of their NON-Blocker
    // Digimon. The Blocker is excluded from the candidate set.
    #[test]
    fn when_opponent_attacks_suspends_non_blockers() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT6-054"], false)); // AncientTroymon (defender)
        // p1's board: the attacker (30), a bystander non-Blocker (31), a Blocker (32).
        g.players[1].battle.push(inst(30, &["T-ATK"], false));
        g.players[1].battle.push(inst(31, &["T-ATK"], false));
        g.players[1].battle.push(inst(32, &["T-BLOCK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The attacker self-suspends on declaring (30 already suspended), so candidates are
                    // p1's UNSUSPENDED non-Blockers — here the bystander 31. The Blocker 32 is excluded.
                    assert!(!options.contains(&32), "Blocker excluded");
                    e.answer_choice(Answer::Iids(vec![31]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 31)
                .unwrap()
                .suspended
        );
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 32)
                .unwrap()
                .suspended
        );
    }

    // [On Deletion]: opt in → play a green Lv.4 [Hybrid] from hand for free.
    #[test]
    fn on_deletion_plays_green_hybrid() {
        let reg = Registry::new(vec![&CARD, &HAND_HYB, &KILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0 deletes
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(inst(10, &["BT6-054"], false)); // p1's AncientTroymon (target)
        g.players[1].hand = vec!["T-HHYB".into()]; // p1's green Lv.4 Hybrid for the [On Deletion]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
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
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HHYB")),
            "green Lv.4 Hybrid played for free"
        );
    }
}
