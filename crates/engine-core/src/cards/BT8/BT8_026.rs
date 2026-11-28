//! BT8-026 Halsemon（ホルスモン） — Blue/Red Digimon, Lv.4, DP 5000, play cost 5, Armor Form, [Beast], Free.
//! Digivolve: Blue Lv.3: Cost 3 / [Special Digivolution Condition] [Digivolve] 2 from [Hawkmon].
//! Effect: ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!         Digimon to prevent that deletion.)
//!         [When Attacking] Delete 1 of your opponent's level 3 Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed cost-area line "Blue Lv.3: Cost 3" PLUS the special name line
//!   "[Digivolve] 2 from [Hawkmon]" (`name_exact: Some("ホークモン")`, level-agnostic, cost 2).
//! - property ＜Armor Purge＞ (§16-19): a printed keyword (`Property::ArmorPurge`).
//! - `[When Attacking]`: delete 1 opponent Digimon whose level is EXACTLY 3 ("level 3 Digimon" —
//!   `min_level(3).max_level(3)`, NOT a ≤3 cap) via `Op::Delete`. Mandatory when one exists; an
//!   empty candidate set skips the box (`Outcome::Nothing`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_026::DELETE_PROMPT;

fn when_attacking_delete_lv3(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        target.into_iter().map(|iid| Op::Delete { iid }).collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-026",
    name: "ホルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Armor,
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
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
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ホークモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Delete 1 of your opponent's level 3 Digimon.",
            "【アタック時】Lv.3の相手のデジモン1体を消滅させる。",
            "【攻擊時】消滅對方1隻Lv.3的數碼寶貝。",
            "【攻击时】消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_delete_lv3(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HAWKMON: CardDef = CardDef {
        number: "T-HAWK",
        name: "ホークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_attacking_deletes_a_level3_only() {
        // Halsemon (already in play, unsuspended) attacks the player; the box deletes the opponent's
        // level-3 Digimon. The level-4 is NOT a candidate.
        let reg = Registry::new(vec![&CARD, &HAWKMON, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // Halsemon over a Hawkmon (so it's a legal board state; entered earlier ⇒ can attack).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-HAWK", "BT8-026"]));
        g.players[1].battle.push(stack_of(2, &["T-O3"])); // level-3 candidate
        g.players[1].battle.push(stack_of(3, &["T-O4"])); // level-4 (not a candidate)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "level-3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "level-4 untouched"
        );
    }
}
