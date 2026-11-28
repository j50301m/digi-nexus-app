//! BT14-028 ShogunGekomon（トノサマゲコモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / digivolve Blue 3 from Lv.4
//! Traits: Amphibian · Form Ultimate · Attribute Virus
//! [Effect]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!   [All Turns][Once Per Turn] When a digivolution card of an opponent's Digimon is trashed, this
//!     Digimon can't be deleted in battle until the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2396 — the immunity also prevents this Digimon's deletion when it LOSES a battle against
//!   the opponent's Security Digimon (a §13-1-8-3 battle is still a battle deletion). Q2397 — it does
//!   NOT prevent an EFFECT deletion (e.g. an opponent's effect that deletes after the battle); only
//!   BATTLE deletion (`Cause::Battle`) is prevented.
//!
//! References: §16-5.

use crate::cards::prelude::*;

fn opp_dv_trashed_grant_battle_immunity(ctx: &Ctx) -> RunResult {
    let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "a digivolution card of an OPPONENT's Digimon": the trashed cards were the opponent's.
    if !hosts
        .iter()
        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![me],
        immunity: Immunity::DeletionInBattle,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-028",
    name: "トノサマゲコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AMPHIBIAN],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns][Once Per Turn]",
            "【お互いのターン】［ターンに1回］",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns][Once Per Turn] When a digivolution card of an opponent's Digimon is trashed, this Digimon can't be deleted in battle until the end of your opponent's turn.",
            "【お互いのターン】［ターンに1回］相手のデジモンの進化元が破棄されたとき、相手のターン終了まで、このデジモンはバトルでは消滅しない。",
            "【雙方回合】［每回合1次］對方數碼寶貝的進化元被廢除時，在對方回合結束前，此數碼寶貝在對戰中不會消滅。",
            "【双方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，直到对方的回合结束为止，此数码宝贝在战斗中不会被消灭。",
        ),
    }],
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| opp_dv_trashed_grant_battle_immunity(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] effect that trashes 1 of iid 20's digivolution cards (drives the broadcast trigger).
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(20),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(20),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-028"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [All Turns] when an opponent's dv-card is trashed, ShogunGekomon gains battle-deletion immunity.
    #[test]
    fn opponent_dv_trash_grants_battle_immunity() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-028"])); // ShogunGekomon
        g.players[0].battle.push(inst(2, &["T-TRASH"])); // the trasher
        g.players[1].battle.push(inst(20, &["T-UND", "T-OTOP"])); // opp Digimon with 1 dv-card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "ShogunGekomon gained battle-deletion immunity"
        );
    }
}
