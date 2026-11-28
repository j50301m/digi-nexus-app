//! BT18-005 Kozenimon（コゼニモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Mutant].
//! Effect: (none)
//! Inherited: [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in
//!            battle, ＜Draw 1＞.
//! Security: (none)
//!
//! - Inherited `[All Turns][Once Per Turn]` (`When::WhenWinningBattle`, `ActiveAt::Inherited` — the
//!   M-B battle-win self-trigger): fires after a §14 Digimon-vs-Digimon battle where the carrier
//!   (＝`ctx.self_iid`, "this Digimon") deleted its opponent AND survived (post ＜Retaliation＞), never
//!   from a §13-1-8-3 Security-Digimon battle. `[All Turns]` (no turn gate). ＜Draw 1＞ =
//!   `Op::Draw { n: 1 }` (a glossary keyword, not an effect — no further branching).

use crate::cards::prelude::*;

fn inherited_battle_win_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-005",
    name: "コゼニモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, ＜Draw 1＞.",
            "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、≪1ドロー≫。",
            "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，《1抽》。",
            "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_battle_win_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier (Kozenimon buried) with enough DP to win a battle.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: when the carrier deletes an opponent's Digimon in battle and survives → ＜Draw 1＞.
    #[test]
    fn draws_on_battle_win() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // The attacker: Kozenimon buried under a 9000-DP carrier.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-005", "T-CAR"], false));
        // A suspended 3000-DP foe (a legal Digimon target the attacker deletes and survives).
        g.players[1].battle.push(stack_of(10, &["T-WF"], true));
        g.players[0].deck = vec!["T-WF".into(), "T-WF".into()]; // ＜Draw 1＞ source
        let deck_before = 2;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe deleted in battle"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "＜Draw 1＞ fired on the battle win"
        );
        assert_eq!(c.players[0].hand.len(), 1, "1 card drawn to hand");
    }
}
