//! EX4-006 Guilmon（ギルモン） — Digimon / Red·Purple / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Reptile].
//! Digivolve: Red/Purple Lv.2: Cost 1 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 0 from [Gigimon]
//!   [On Play] If the total number of cards in both players' trashes is 20 or more, this Digimon
//!     gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3440, Q3441.

use crate::cards::prelude::*;

fn on_play_rush(ctx: &Ctx) -> RunResult {
    let total: usize = (0..2usize).map(|__seat| ctx.game.trash_len(__seat)).sum();
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if total < 20 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![self_iid],
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-006",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ギギモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] If the total number of cards in both players' trashes is 20 or more, this Digimon gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.)",
            "【登場時】お互いのトラッシュ合計が20枚以上なら、このターンの間、このデジモンは≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。",
            "【登場時】若雙方廢卡區的卡片合計有20張以上，在這個回合，此數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。",
            "【登场时】若双方的废弃区中合计有20张或更多卡牌，则本回合中，此数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_rush(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn play_with_trash(total: usize) -> Game {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].hand = vec!["EX4-006".into()];
        // Split the total trash across both players (Q3440: it's the SUM).
        let mine = total / 2;
        let theirs = total - mine;
        g.players[0].trash = vec!["EX4-006".into(); mine];
        g.players[1].trash = vec!["EX4-006".into(); theirs];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().clone()
    }

    fn played_iid(g: &Game) -> crate::Iid {
        g.players[0].battle.last().expect("played Guilmon").iid
    }

    #[test]
    fn gains_rush_when_combined_trash_20_plus() {
        let c = play_with_trash(20);
        let iid = played_iid(&c);
        let reg = Registry::new(vec![&CARD]);
        assert!(
            crate::has_keyword(&c, &reg, iid, Property::Rush),
            "＜Rush＞ granted when both trashes total 20"
        );
    }

    #[test]
    fn no_rush_below_20() {
        let c = play_with_trash(19);
        let iid = played_iid(&c);
        let reg = Registry::new(vec![&CARD]);
        assert!(
            !crate::has_keyword(&c, &reg, iid, Property::Rush),
            "no ＜Rush＞ when the combined trash total is 19"
        );
    }
}
