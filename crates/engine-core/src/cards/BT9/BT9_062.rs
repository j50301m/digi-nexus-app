//! BT9-062 Raptordramon（ラプタードラモン） — Black Digimon, Lv.4, DP 6000, play cost 5, Champion, [Cyborg]/[X-Antibody],
//! Vaccine.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [End of Attack] If this Digimon has [Alphamon] in its name, delete 1 of your opponent's
//!            Digimon with a play cost of 5 or less.
//! Security: (none)

use crate::card_query::catalog::bt9_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_062::DELETE_PICK;

fn end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Alphamon] in its name" — the carrier's current top-card name (alias-aware).
    let has_alphamon = top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_ALPHAMON));
    if !has_alphamon {
        return Ok(Outcome::Nothing);
    }
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-062",
    name: "ラプタードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Attack]",
            "【アタック終了時】",
            "【攻擊結束時】",
            "【攻击结束时】",
        )),
        text: PromptText::new(
            "[End of Attack] If this Digimon has [Alphamon] in its name, delete 1 of your opponent's Digimon with a play cost of 5 or less.",
            "【アタック終了時】このデジモンが名称に「アルファモン」を含むとき、登場コスト5以下の相手のデジモン1体を消滅させる。",
            "【攻擊結束時】此數碼寶貝名稱包含「阿爾法獸」時，消滅對方1隻登場消耗值5以下的數碼寶貝。",
            "【攻击结束时】当此数码宝贝的名称中包含“阿尔法兽”时，消灭对方1只登场费用不高于5的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| end_of_attack(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An Alphamon-named carrier (Raptordramon rides under it).
    static ALPHA: CardDef = CardDef {
        number: "T-ALPHA",
        name: "アルファモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A non-Alphamon carrier.
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost 5 (deletable).
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Confirm the inherited box deletes a ≤5-cost opponent Digimon when the carrier is named Alphamon.
    // An inert security Option: no [Security] effect, no battle — the check just trashes it,
    // so the attack no longer wins outright (§1-2 would end the game before [End of Attack]).
    static SEC_INERT_TSEC062B: CardDef = CardDef {
        number: "T-SEC062B",
        name: "T-SEC062B",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn alphamon_carrier_deletes_le5() {
        let reg = Registry::new(vec![&CARD, &ALPHA, &OPP5, &SEC_INERT_TSEC062B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // BT9-062 buried under an [Alphamon] top (Vec tail = active top) so the inherited box's name
        // gate ("if this Digimon has [Alphamon] in its name") reads the carrier's Alphamon top.
        g.players[0].battle.push(inst(1, &["BT9-062", "T-ALPHA"]));
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        g.players[1].security = vec!["T-SEC062B".into()]; // keep the game undecided
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The attack may pause on the security check; resolve picks until idle, choosing the lone
        // deletable target when offered.
        let mut r = r;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            r = e.answer_choice(Answer::Iids(vec![10]));
            guard += 1;
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5-cost opponent Digimon was deleted at end of attack (Alphamon carrier)"
        );
    }

    // A non-Alphamon carrier → the inherited box does nothing.
    #[test]
    fn non_alphamon_carrier_no_delete() {
        let reg = Registry::new(vec![&CARD, &OTHER, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-OTHER", "BT9-062"]));
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            r = e.answer_choice(Answer::Iids(vec![]));
            guard += 1;
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no delete (carrier is not named Alphamon)"
        );
    }
}
