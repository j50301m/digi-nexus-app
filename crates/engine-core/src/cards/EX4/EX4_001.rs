//! EX4-001 Missimon（ミサイモン） — Digi-Egg / Blue / Lv.2 / In-Training / [Machine]/[Blue Flare].
//! Digivolve: (none — Digi-Egg).
//! [Effect] (none)
//! [Inherited] [On Deletion] If you have a Digimon in play, ＜Draw 1＞. (Draw 1 card from your deck.)
//! [Security] (none)
//! Q&A:
//!   Q3437 — the [On Deletion] activates AFTER this card has moved to the trash, so the Digimon this
//!     card was a digivolution card of is NOT in the battle area when the condition is checked (it
//!     can't count itself). The pure-run resolves the PENDING after the stack has scattered, so
//!     `all_digimons(your_digimon())` already excludes the just-deleted host — matching Q3437.
//!
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`, `When::OnDeletion` self-trigger): if the
//!   controller still has ≥1 field Digimon, ＜Draw 1＞ (`Op::Draw { n: 1 }`); else nothing.

use crate::cards::prelude::*;

fn on_deletion_draw(ctx: &Ctx) -> RunResult {
    // Q3437: actual deletion removes the host; at an added timing it can still count.
    if ctx.all_digimons(Filter::your_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-001",
    name: "ミサイモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If you have a Digimon in play, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【消滅時】自分のデジモンがいるなら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【消滅時】若場上存在我方數碼寶貝，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【消灭时】若我方的场上存在数码宝贝，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn setup(with_other: bool) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &HOST, &BIG, &OTHER, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks & deletes p0's host stack
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // Missimon (egg, bottom) under HOST (top), suspended so it can be attacked.
        g.players[0]
            .battle
            .push(inst(1, &["EX4-001", "T-HOST"], true));
        if with_other {
            g.players[0].battle.push(inst(2, &["T-OTH"], false));
        }
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        (g, reg)
    }

    fn run_attack(g: Game, reg: &Registry) -> Game {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().clone()
    }

    #[test]
    fn draws_when_you_have_another_digimon() {
        let (g, reg) = setup(true);
        let before = g.players[0].hand.len();
        let c = run_attack(g, &reg);
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host stack deleted"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "drew 1 because another Digimon remained"
        );
    }

    #[test]
    fn no_draw_when_no_digimon_remains() {
        let (g, reg) = setup(false);
        let before = g.players[0].hand.len();
        let c = run_attack(g, &reg);
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host stack deleted"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before,
            "no draw — no Digimon in play after deletion"
        );
    }
}
