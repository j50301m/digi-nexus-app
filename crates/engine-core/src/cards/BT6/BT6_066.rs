//! BT6-066 PileVolcamon（パイルボルケーモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Cyborg], Data.
//! Digivolve: Black Lv.5: Cost 3.
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!         [Opponent's Turn][Once Per Turn] When one of your other Digimon is deleted, trigger
//!         ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash 1 card from the top of one of
//!         your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon,
//!         you can't trash any more cards.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_066::DEDIGI_TARGET;

fn on_other_deleted_dedigivolve(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn] only
    }
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-066",
    name: "パイルボルケーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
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
            "[Opponent's Turn][Once Per Turn] When one of your other Digimon is deleted, trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【相手のターン】［ターンに1回］他の自分のデジモンが消滅したとき、相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【對方回合】［每回合1次］我方其他數碼寶貝消滅時，將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【对方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_other_deleted_dedigivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MY_OTHER: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon stacked Lv.3 → Lv.5 so a De-Digivolve trashes its top.
    static OPP_BASE: CardDef = CardDef {
        number: "T-OBASE",
        name: "OppBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A big opponent attacker (on the opponent's turn) that deletes MY_OTHER in battle.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn has_printed_reboot() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-066"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    // [Opponent's Turn]: when my OTHER Digimon is deleted in battle on the opponent's turn,
    // ＜De-Digivolve 1＞ trashes the top of a chosen opponent Digimon (Lv.5 → Lv.3).
    #[test]
    fn de_digivolves_opponent_when_my_other_deleted() {
        let reg = Registry::new(vec![&CARD, &MY_OTHER, &OPP_BASE, &OPP_TOP, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // on p1's side
        // p0: PileVolcamon (iid 1) + a small OTHER Digimon (iid 2, suspended so it can be attacked).
        g.players[0].battle.push(stack_of(1, &["BT6-066"], false));
        g.players[0].battle.push(stack_of(2, &["T-MINE"], true));
        // p1: the attacker (iid 20) + a stacked Digimon (iid 21) to De-Digivolve.
        g.players[1].battle.push(stack_of(20, &["T-KILL"], false));
        g.players[1]
            .battle
            .push(stack_of(21, &["T-OBASE", "T-OTOP"], false));
        let mut e = Engine::new(g, &reg);
        // p1 attacks the suspended MY_OTHER (iid 2); it loses (2000 < 15000) and is deleted →
        // PileVolcamon's [Opponent's Turn] reactor fires for p0.
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&21) => {
                    e.answer_choice(Answer::Iids(vec![21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The opponent's Digimon (iid 21) lost its top card to ＜De-Digivolve 1＞ → now Lv.3.
        let top = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 21)
            .and_then(|i| i.stack_top())
            .map(String::as_str);
        assert_eq!(
            top,
            Some("T-OBASE"),
            "De-Digivolve trashed the Lv.5 top → Lv.3 base remains"
        );
    }
}
