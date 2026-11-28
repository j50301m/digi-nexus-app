//! BT3-109 Back for Revenge!（リターンマッチだ！） — Purple Option, play cost 2.
//! Effect: [Main] 1 of your Digimon gains "[On Deletion] Play this card without paying its memory
//!         cost. Any [On Play] effects on Digimon played with this effect don't activate" for the
//!         turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_109::GRANT_PICK;

fn grant_revenge(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "BT3-109".to_string(),
        effect_idx: 1, // the granted [On Deletion] body below
        expires: Duration::ThisTurn,
    }]))
}

fn granted_on_deletion_replay(ctx: &Ctx) -> RunResult {
    // Q1147: replay only the deleted top; its digivolution cards stay in the trash.
    let Some(Deletion { top, owner, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    // Only a Digimon card replays (a §17 0-DP top turned Tamer by ＜De-Digivolve＞ doesn't — and a
    // placement op re-validates the card type fail-closed anyway).
    if ctx
        .registry
        .get(top)
        .is_none_or(|d| d.printed_card_type() != CardType::Digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(idx) = ctx.deleted_card_trash_index() else {
        return Ok(Outcome::Nothing); // the deleted top is no longer in the trash
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: *owner,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: false, // "Any [On Play] effects … don't activate"
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-109",
    name: "リターンマッチだ！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon gains \"[On Deletion] Play this card without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate\" for the turn.",
                "【メイン】このターンの間、自分のデジモン1体は「【消滅時】このカードをコストを支払わずに登場させる。この効果で登場したデジモンの【登場時】効果は発揮しない。」の効果を得る。",
                "【主要】此回合內，我方1隻數碼寶貝獲得「【消滅時】不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。」的效果。",
                "【主要】本回合中，我方的1只数码宝贝获得“【消灭时】不支付费用登场此卡牌。通过此效果登场的数码宝贝不发动【登场时】效果”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Play this card without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate",
                "【消滅時】このカードをコストを支払わずに登場させる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【消滅時】不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【消灭时】不支付费用登场此卡牌。通过此效果登场的数码宝贝不发动【登场时】效果",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| grant_revenge(ctx),
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_replay(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE_SRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The grant target — a 1000-DP Digimon that will lose a battle and be deleted.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] grants the [On Deletion] box to T-WEAK. When T-WEAK is deleted THE SAME TURN (the grant
    // is "for the turn"), it replays itself from the trash for free. Here T-WEAK loses a battle on
    // p0's own turn (attacks a stronger suspended opponent Digimon). Revert effect[1] / the grant
    // and it stays in the trash.
    #[test]
    fn granted_on_deletion_replays_self_from_trash() {
        // A strong suspended opponent Digimon T-WEAK will attack and lose to (battle deletion).
        static STRONG: CardDef = CardDef {
            number: "T-STRONG",
            name: "Strongmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE_SRC, &WEAK, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-PSRC"], false)); // purple §4-22 source
        g.players[0].battle.push(inst(2, &["T-WEAK"], false)); // the grant target (will attack + die)
        g.players[0].hand = vec!["BT3-109".into()];
        g.players[1].battle.push(inst(10, &["T-STRONG"], true)); // a suspended (attackable) 8000 wall
        let mut e = Engine::new(g, &reg);
        // Use the Option, granting the [On Deletion] box to T-WEAK (iid 2).
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        // T-WEAK (1000) attacks T-STRONG (8000) on p0's OWN turn and is deleted in battle → its
        // granted [On Deletion] replays it from the trash for free, same turn.
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // T-WEAK is back on p0's field (replayed from the trash) and not lingering in the trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| { i.stack_top().map(|s| s.as_str()) == Some("T-WEAK") }),
            "the deleted Digimon replayed itself from the trash for free"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-WEAK"));
    }
}
