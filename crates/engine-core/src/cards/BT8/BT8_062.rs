//! BT8-062 SkullKnightmon Cavalier Mode（スカルナイトモン：騎馬モード） — Black Digimon, Lv.4, DP 5000, play cost 4, Champion,
//! [Enhancement], Virus.
//! Digivolve: Black Lv.3: Cost 3; Black Lv.4: Cost 1.
//! Effect: (Rule) Name: Also treated as [SkullKnightmon] and [DeadlyAxemon].
//!         [When Digivolving] This Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles
//!         against Security Digimon) and ＜Blocker＞ (When an opponent's Digimon attacks, you may
//!         suspend this Digimon to force the opponent to attack it instead) until the end of your
//!         opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - two digivolve lines (Q: a Lv.3 line at cost 3, AND a Lv.4 line at cost 1 — e.g. digivolve from
//!   another Lv.4 SkullKnightmon for 1).
//!
//! References: Q1745.

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Grant SELF ＜Jamming＞ + ＜Blocker＞ until the end of the opponent's next turn (no choice).
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Jamming,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-062",
    name: "スカルナイトモン：騎馬モード",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
            colors: &[Color::Black],
            level: Some(4),
            cost: 1,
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
    traits: &[crate::TypeTrait::ENHANCEMENT],
    // (Rule) Q1745: always also treated as names [SkullKnightmon] and [DeadlyAxemon].
    also_named: &["スカルナイトモン", "デッドリーアックスモン"],
    effect_texts: &[EffectText {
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
            "[When Digivolving] This Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) and ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead) until the end of your opponent's next turn.",
            "【進化時】次の相手のターン終了時まで、このデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）と≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
            "【進化時】在下一個對方回合結束前，此數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）和《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
            "【进化时】直到下个对方的回合结束时为止，此数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）和《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Skullbase",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1745: the (Rule) name aliases.
    #[test]
    fn also_treated_as_skullknightmon_and_deadlyaxemon() {
        assert!(
            crate::test_name_is(&CARD, "スカルナイトモン"),
            "also [SkullKnightmon]"
        );
        assert!(
            crate::test_name_is(&CARD, "デッドリーアックスモン"),
            "also [DeadlyAxemon]"
        );
        assert!(
            crate::test_name_is(&CARD, "スカルナイトモン：騎馬モード"),
            "keeps its printed name"
        );
    }

    // [When Digivolving]: gains ＜Jamming＞ + ＜Blocker＞.
    #[test]
    fn when_digivolving_grants_jamming_and_blocker() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LV3"])); // the Lv.3 source
        g.players[0].hand = vec!["BT8-062".into()];
        g.players[0].deck = vec!["T-LV3".into(); 3]; // §8-1-3 draw filler
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "gained ＜Jamming＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞"
        );
    }
}
