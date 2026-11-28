//! BT11-005 Koromon（コロモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Opponent's Turn][Once Per Turn] When an opponent's Digimon is deleted, if this
//!            Digimon has [Greymon] in its name, ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! Q2046: if THIS Digimon ([Greymon]-named, carrying Koromon) and the opponent's Digimon are deleted
//! AT THE SAME TIME, the box does NOT fire — the carrier is gone, so Koromon's inherited box is no
//! longer live to respond.

use crate::card_query::catalog::bt11_005 as query;
use crate::cards::prelude::*;

fn on_opp_deletion_greymon_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    // "if this Digimon has [Greymon] in its name" — the CARRIER's active top name (alias-aware).
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_GREYMON))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-005",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn][Once Per Turn]",
            "【相手のターン】[ターンに1回]",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn][Once Per Turn] When an opponent's Digimon is deleted, if this Digimon has [Greymon] in its name, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【相手のターン】[ターンに1回]相手のデジモンが消滅したとき、このデジモンが名称に「グレイモン」を含むなら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【對方回合】［每回合1次］對方的數碼寶貝消滅時，若此數碼寶貝的名稱包含「暴龍獸」，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【对方的回合】[每回合1次]当对方的数码宝贝被消灭时，若此数码宝贝名称中包含“暴龙兽”，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_opp_deletion_greymon_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A fixed deleter (owned by p1) that deletes p1's own Digimon iid 4 — that Digimon is an
    /// opponent of p0, so p0's [Opponent's Turn] box may fire on p1's turn. (p1 deleting its own
    /// Digimon by its own effect keeps it the simplest single-deletion rig — `owner == p1`, the
    /// opponent of p0.)
    fn run_fixed(carrier_top: &'static str) -> usize {
        static FIXED_DEL: CardDef = CardDef {
            number: "T-FDEL",
            name: "FixedDeleter",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(4),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREYMON, &AGUMON, &OPP, &FIXED_DEL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn = [Opponent's Turn] for p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-005", carrier_top]));
        g.players[0].deck = vec!["T-AGU".into(); 3];
        g.players[1].battle.push(inst(3, &["T-FDEL"]));
        g.players[1].battle.push(inst(4, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().players[0].hand.len()
    }

    #[test]
    fn draws_on_opp_deletion_when_carrier_is_greymon() {
        assert_eq!(
            run_fixed("T-GREY"),
            1,
            "[Greymon] carrier drew 1 on an opponent's Digimon deletion"
        );
    }

    #[test]
    fn no_draw_when_carrier_not_greymon() {
        assert_eq!(run_fixed("T-AGU"), 0, "non-[Greymon] carrier → no draw");
    }
}
