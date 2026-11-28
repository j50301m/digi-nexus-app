//! BT2-083 Millenniummon（ミレニアモン） — White Digimon, Lv.7, DP 13000, play cost 15, Ultimate, [Composite], Virus.
//! Digivolve: Black/Purple Lv.6: Cost 6.
//! Effect: [When Digivolving] Return 1 of your opponent's Digimon to the bottom of their deck.
//!         (Trash all of the digivolution cards of that Digimon.)
//!         [On Deletion] If this card had digivolution cards, you may play this card from your
//!         trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_083::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt2_083::REPLAY_GATE;

// [When Digivolving] Return 1 of your opponent's Digimon to the bottom of their deck.
fn when_digivolving_bounce(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &BOUNCE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

// [On Deletion] If this card had digivolution cards, you may play this card from your trash free.
fn on_deletion_replay(ctx: &ActivationCtx) -> RunResult {
    let Some(Deletion {
        had_digivolution,
        owner,
        ..
    }) = ctx.event.single_deletion().cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    if !had_digivolution {
        return Ok(Outcome::Nothing); // "If this card HAD digivolution cards"
    }
    // Use the original source; another same-number copy cannot replace it.
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing); // not in the trash (degenerate)
    };
    if !ctx.activation_gate(&REPLAY_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: owner,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-083",
    name: "ミレニアモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    level: CardNumber::new(7),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(15),
    // §8-1-2-1: the printed "Black/Purple Lv.6: cost 6" line is the OR of two colours — a black
    // OR a purple Lv.6 source qualifies (this codebase models a multi-colour line as alternatives).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE],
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
                "[When Digivolving] Return 1 of your opponent's Digimon to the bottom of their deck. (Trash all of the digivolution cards of that Digimon.)",
                "【進化時】相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【進化時】將對方1隻數碼寶貝放回卡組下面。廢除該數碼寶貝所持有的進化元。",
                "【进化时】将对方的1只数码宝贝放回到其卡组最下方，丢弃该数码宝贝的所有进化源。",
            ),
        },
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
                "[On Deletion] If this card had digivolution cards, you may play this card from your trash without paying its memory cost.",
                "【消滅時】このデジモンが進化元を持っていたとき、自分のトラッシュから、このカードをコストを支払わずに登場できる。",
                "【消滅時】此數碼寶貝曾持有進化元時，此卡片從我方廢卡區中不需耗費消耗值即可登場。",
                "【消灭时】当此数码宝贝持有进化源时，可以从我方的废弃区中不支付费用登场此卡牌。",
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
                run: |ctx| when_digivolving_bounce(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_replay(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black Lv.6 base for the digivolve path (printed line: black Lv.6 cost 6 from a Lv.5).
    static B6: CardDef = CardDef {
        number: "T-B6",
        name: "Blacksixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A PURPLE Lv.6 base — exercises the OR-colour digivolve line (§8-1-2-1).
    static P6: CardDef = CardDef {
        number: "T-P6",
        name: "Purplesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &B6, &FOE, &FILLER, &P6])
    }

    // §8-1-2-1: a PURPLE Lv.6 base must also be able to digivolve into Millenniummon (the printed
    // "Black/Purple Lv.6" line is the OR of both colours). Revert the second `DigivolveReq` and
    // `can_digivolve` returns false here → this fails.
    #[test]
    fn digivolves_from_a_purple_lv6_base() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-P6"]));
        g.players[0].hand = vec!["BT2-083".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // It must be a legal digivolve (not an immediate no-op Idle).
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "purple Lv.6 base can digivolve into Millenniummon"
        );
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT2-083")),
            "Millenniummon is now the top of the purple base's stack"
        );
    }

    // [When Digivolving]: digivolving B6 → Millenniummon bounces 1 opponent Digimon to deck bottom.
    #[test]
    fn when_digivolving_bounces_opponent_to_deck_bottom() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-B6"]));
        g.players[0].hand = vec!["BT2-083".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was bounced"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-FOE"),
            "to deck bottom"
        );
    }

    // [On Deletion] (N7): a Millenniummon WITH digivolution cards, deleted, may replay itself from
    // the trash for free. Drive a real deletion via a -13000 DP drop (§17-1-3-1).
    #[test]
    fn on_deletion_replays_self_when_it_had_digivolution_cards() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // Millenniummon over a digivolution card (stack.len() == 2 → had_digivolution true).
        let mut m = inst(1, &["T-B6", "BT2-083"]);
        m.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-13000),
            crate::DurationData::ThisTurn, // drop to 0 → §17 deletion
        ));
        g.players[0].battle.push(m);
        g.players[0].deck = vec!["T-FILL".into()]; // a card so the replay's [On Play] etc. is safe
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The original digivolution card (T-B6) stayed in the trash; Millenniummon is back on field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-083")),
            "Millenniummon replayed itself from the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-B6"),
            "its digivolution card stayed in trash"
        );
    }

    // N7 negative: with NO digivolution cards (a fresh hard-played Millenniummon), the [On Deletion]
    // replay is not offered.
    #[test]
    fn on_deletion_no_replay_without_digivolution_cards() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        let mut m = inst(1, &["BT2-083"]); // a single-card stack → had_digivolution false
        m.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-13000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(m);
        let mut e = Engine::new(g, &reg);
        // No yes/no gate should appear → the deletion settles with no replay.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-083")),
            "no digivolution cards → no replay"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT2-083"),
            "it went to the trash"
        );
    }
}
