//! EX2-037 Reapermon（ゴクモン） — Digimon / Black / Lv.6 / DP 11000 / play 12 / Mega / Virus / [Cyborg].
//! Digivolve: Black Lv.5: Cost 4.
//! [Effect] ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!          [Opponent's Turn][Once Per Turn] When an opponent's Digimon becomes unsuspended,
//!            ＜De-Digivolve 1＞ that Digimon. (Trash 1 card from the top of your opponent's Digimon.
//!            If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more
//!            cards.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3327 — reacts to an opponent's Digimon unsuspending during the opponent's unsuspend phase.
//!   Q3328 — with multiple simultaneous unsuspends, you choose one (the OPT limits it to one).
//!   Q3329 — you CAN'T decline to preserve the OPT limit (mandatory). Q3330 — it activates even when
//!   the target has no digivolution cards or is level 3 (＜De-Digivolve＞ just does nothing then).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_037::DEDIGIVOLVE_PICK;

fn opp_unsuspend_dedigivolve(ctx: &Ctx) -> RunResult {
    // [Opponent's Turn] only.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let candidates: Vec<Iid> = members
        .iter()
        .filter(|m| m.owner != ctx.controller && m.facts.is_digimon)
        .map(|m| m.iid.clone())
        .filter(|iid| find_instance(ctx.game, iid).is_some())
        .collect();
    // Q3328: choose one of the simultaneous subjects.
    let selected = match candidates.as_slice() {
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(candidates, 1, 1, &DEDIGIVOLVE_PICK)?
            .first()
            .cloned(),
    };
    let Some(iid) = selected else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-037",
    name: "ゴクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Reboot],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Opponent's Turn][Once Per Turn]",
            "【相手のターン】［ターンに1回］",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn][Once Per Turn] When an opponent's Digimon becomes unsuspended, ＜De-Digivolve 1＞ that Digimon. (Trash 1 card from the top of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【相手のターン】［ターンに1回］相手のデジモンがアクティブになったとき、そのデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【對方回合】［每回合1次］對方的數碼寶貝為活動狀態時，將1隻該狀態的數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【对方的回合】[每回合1次]当对方的数码宝贝转换为活跃状态时，将其中1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| opp_unsuspend_dedigivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // An opponent [Main] effect that unsuspends its own suspended Digimon (iid 10).
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Opponent's turn: an opponent Digimon unsuspends → Reapermon De-Digivolves it (top card trashed).
    #[test]
    fn opp_digimon_unsuspend_is_dedigivolved() {
        let reg = Registry::new(vec![&CARD, &LOW, &HIGH, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-037"], false)); // my Reapermon
        // Opponent's Digimon (iid 10): stack [LOW, HIGH], starts suspended, with the unsuspender.
        g.players[1]
            .battle
            .push(inst(10, &["T-LOW", "T-HIGH"], true));
        g.players[1].battle.push(inst(11, &["T-UNS"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 11 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("survives");
        assert_eq!(
            target.stack().len(),
            1,
            "top digivolution card trashed by De-Digivolve"
        );
        assert_eq!(
            target.stack_top().map(String::as_str),
            Some("T-LOW"),
            "reverted to the lower form"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-HIGH"),
            "the trashed top went to trash"
        );
    }

    #[test]
    fn reapermon_has_reboot() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-037"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }
}
