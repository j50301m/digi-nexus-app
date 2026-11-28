//! EX7-056 Orochimon（オロチモン） — Purple Digimon, Lv.5, DP 6000, play cost 6, Ultimate, Virus, [Dark Dragon].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!     opponent to attack it instead.)
//!   [On Deletion] Trash 1 card in your hand. Then, delete 1 of your opponent's level 3 Digimon and
//!     1 of their level 4 Digimon.
//! [Inherited] ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!   battled.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_056::DELETE_LV3;
use crate::decision::prompt::catalog::ex7_056::DELETE_LV4;
use crate::decision::prompt::catalog::ex7_056::TRASH_PICK;

/// `[On Deletion]`: trash 1 hand card (mandatory, sequential), then delete 1 opponent Lv.3 and 1
/// opponent Lv.4 Digimon (independent picks).
fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // (1) "Trash 1 card in your hand." — mandatory when the hand is non-empty (not a "by" cost).
    let hand_len = ctx.game.own_hand().len();
    if hand_len > 0 {
        let idxs = ctx.pick_zone_cards_for_prompt(
            p,
            p,
            CardZone::Hand,
            CardFilter::any(),
            1,
            1,
            &TRASH_PICK,
        )?;
        if let picks @ [_, ..] = idxs.as_slice() {
            ops.push(Op::TrashFromHand {
                player: p,
                indices: picks.to_vec(),
            });
        }
    }
    if ops.is_empty() {
        // An empty hand trashes nothing; the deletions are not conditioned on it.
        return delete_both_levels(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_both_levels(ctx)
    }))
}

fn delete_both_levels(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Both targets are chosen before either deletion resolves.
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_LV3,
    )? {
        ops.push(Op::Delete { iid: t });
    }
    // (3) delete 1 opponent level-4 Digimon (skipped when none).
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(4).max_level(4),
        false,
        &DELETE_LV4,
    )? {
        ops.push(Op::Delete { iid: t });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX7-056",
    name: "オロチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Trash 1 card in your hand. Then, delete 1 of your opponent's level 3 Digimon and 1 of their level 4 Digimon.",
            "【消滅時】自分の手札1枚を破棄する。その後、Lv.3とLv.4の相手のデジモン1体ずつを消滅させる。",
            "【消滅時】廢除我方手牌1張。之後，消滅對方Lv.3和Lv.4的數碼寶貝各1隻。",
            "【消灭时】丢弃我方的1张手牌。此后，消灭对方1只Lv.3的数码宝贝和1只Lv.4的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    // Inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    /// Orochimon (6000) attacks a suspended 9000 Lv.5 and dies, firing its `[On Deletion]`.
    /// `hand` is p0's hand; `script` answers the box. Returns the committed board.
    fn suicide_attack(hand: &[&str], script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &FODDER, &LV3, &LV4, &LV5]);
        let mut g = base_game();
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].battle.push(inst(1, &["EX7-056"]));
        g.players[1].battle.push(inst(20, &["T-L3"]));
        g.players[1].battle.push(inst(21, &["T-L4"]));
        let mut big = inst(22, &["T-L5"]);
        big.suspended = true; // §11-3: a legal attack target
        // A 9000-DP Lv.5 that Orochimon (6000) cannot beat.
        big.buffs_mut().push(Buff::rule(
            BuffKind::Dp(3000),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        let mut step = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(22),
        });
        let mut answers = script.iter();
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = e.decision().expect("decision");
            let label = decision.prompt.label.as_ref();
            if label == Some(&DELETE_LV3) || label == Some(&DELETE_LV4) {
                assert!(e.game().players[0].hand.is_empty());
                if !hand.is_empty() {
                    assert!(e.game().players[0].trash.iter().any(|c| c == "T-FOD"));
                }
                assert!(e.game().players[1].battle.iter().any(|i| i.iid == 20));
            }
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                _ => answers.next().expect("scripted answer").clone(),
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(answers.next().is_none());
        e.committed().clone()
    }

    // Trash 1 hand card, then delete an opponent Lv.3 AND an opponent Lv.4 — the Lv.5 survives.
    #[test]
    fn trashes_then_deletes_lv3_and_lv4() {
        let c = suicide_attack(
            &["T-FOD"],
            &[
                Answer::Indices(vec![0]), // trash hand index 0
                Answer::Iids(vec![20]),   // delete the Lv.3
                Answer::Iids(vec![21]),   // delete the Lv.4
            ],
        );
        assert!(c.players[0].hand.is_empty(), "the hand card was trashed");
        assert!(c.players[0].trash.iter().any(|x| x == "T-FOD"));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 21));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 22),
            "the Lv.5 is outside both level filters"
        );
    }

    // Empty hand: the deletes still run (the trash is sequential, not a "by" cost).
    #[test]
    fn empty_hand_still_deletes() {
        let c = suicide_attack(&[], &[Answer::Iids(vec![20]), Answer::Iids(vec![21])]);
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 21));
    }

    // Inherited ＜Retaliation＞ on the carrier.
    #[test]
    fn inherited_retaliation() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-056", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
