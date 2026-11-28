//! BT12-053 MetallifeKuwagamon（メタリフェクワガーモン） — Green Digimon, Lv.5, DP 7000, play cost 6, Ultimate, Virus,
//!         [Insectoid].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect] [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/＜Save＞ in text
//! [Inherited] [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!             gain 1 memory.
//! [Security] (none)
//!
//! - digivolve lines: the printed Green Lv.4 cost-3 PLUS the `[Special Digivolution Condition]`
//!   "[Digivolve] 3 from a Lv.4 with ＜Save＞ in its text" (N1 — `level: Some(4), prints_save: true`).
//! - `prints_save: true` — §4-23-1: the ≪セーブ≫ icon is printed on this card's own face (here on a
//!   requirement line), and §4-23-3 does not ask it to be usable. It does NOT give the card the
//!   ＜Save＞ ability — only the text.
//! - inherited `[Your Turn][Once Per Turn]`: when the carrier deletes an opponent's Digimon in a §14
//!   battle and survives, gain 1 memory (the BT3-050 `When::WhenWinningBattle` idiom; `[Your Turn]`
//!   gates out a blocker's battle win on the opponent's turn).

use crate::cards::prelude::*;

fn inherited_battle_delete_memory(ctx: &Ctx) -> RunResult {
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
    number: "BT12-053",
    name: "メタリフェクワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from a Lv.4 w/＜Save＞ in text.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, gain 1 memory.",
            "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
            "【我方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
            "【我方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_battle_delete_memory(ctx),
        },
    )],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn save_digivolve_line_is_prints_save() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD),
            "its own printed requirement line shows the ≪セーブ≫ icon (§4-23-1)"
        );
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[1].level, Some(4));
        assert!(CARD.digivolve[1].prints_save);
        assert_eq!(CARD.digivolve[1].cost, 3);
    }

    // A Lv.4 ＜Save＞-printing source can digivolve into MetallifeKuwagamon (the special line).
    #[test]
    fn save_source_satisfies_special_line() {
        static SAVE_LV4: CardDef = CardDef {
            number: "T-S4",
            name: "Savemon",
            card_type: CardType::Digimon,
            colors: &[Color::Black], // a DIFFERENT colour — proves the special line is colour-agnostic
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            prints_save: true,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SAVE_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT12-053".into()];
        let r = crate::sim::Reader::new(&g, &reg);
        assert!(
            r.can_digivolve(0, 0, 1),
            "a Lv.4 ＜Save＞-text source satisfies the special digivolve line"
        );
    }

    // inherited [Your Turn][Once Per Turn]: a battle win on your turn gains 1 memory.
    #[test]
    fn inherited_battle_win_gains_memory() {
        // The carrier top (a vanilla Lv.6) over a buried MetallifeKuwagamon, beating a weaker foe.
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static FOE: CardDef = CardDef {
            number: "T-FOE",
            name: "Foemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        // The attacker carries a buried MetallifeKuwagamon (inherited box live) and is unsuspended.
        g.players[0].battle.push(inst(1, &["BT12-053", "T-TOP"]));
        // A suspended foe to attack (so the attack hits the Digimon, §11-2-7-1).
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-FOE".into()]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The foe was deleted in battle and the inherited box gained 1 memory.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe deleted in battle"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "inherited battle-win gained 1 memory"
        );
    }
}
