//! EX11-019 Shoemon（シューモン） — Digimon / Yellow / Lv.3 / DP 2000 / play cost 3 / Rookie / Virus /
//!   [Puppet]/[LIBERATOR].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Effect]
//!   [On Deletion] You may play 1 [Familiar] Token. (Digimon/Yellow/3000 DP/[On Deletion] 1 of your
//!     opponent's Digimon gets -3000 DP for the turn.)
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it
//!     isn't deleted.)
//! [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_019::PLAY_FAMILIAR_GATE;

/// `[On Deletion]`: optionally play 1 [Familiar] Token (the BT22-040 idiom).
fn on_deletion_play_familiar(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&PLAY_FAMILIAR_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT22-Familiar-Token".to_string(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-019",
    name: "シューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may play 1 [Familiar] Token. (Digimon/Yellow/3000 DP/[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.)",
            "【消滅時】「使い魔」（デジモン・黄・DP3000・【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。）トークン1体を登場できる。",
            "【消滅時】1隻「使役魔」（數碼寶貝・黃・DP3000・【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000）的指示物可以登場。",
            "【消灭时】可以登场1只“使魔”（数码宝贝·黄色·DP3000·【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。）的替代卡。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_play_familiar(ctx),
        },
    )],
    // [Inherited] ＜Barrier＞ — a role-scoped grant of the §16-25 keyword (BT13-043 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_familiar_token::CARD as FAMILIAR;

    // A Lv.4 top so Shoemon's INHERITED ＜Barrier＞ is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Option that deletes p0's own iid 1 (opens the [On Deletion] by an effect).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "T-DEL",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"パペット型")
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        // Inherited ＜Barrier＞ is a role-scoped grant.
        assert!(
            CARD.persistent
                .iter()
                .any(|p| p.active_at == ActiveAt::Inherited)
        );
    }

    // Inherited ＜Barrier＞: while Shoemon is a digivolution card under a top, the top has the keyword.
    #[test]
    fn inherited_grants_barrier() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX11-019", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    // [On Deletion]: when Shoemon is deleted by an effect, it may play 1 [Familiar] Token.
    #[test]
    fn on_deletion_plays_familiar_token() {
        let reg = Registry::new(vec![&CARD, &DEL, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-019"]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into the [Familiar] gate
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shoemon was deleted"
        );
        let tokens = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("BT22-Familiar-Token"))
            .count();
        assert_eq!(tokens, 1, "the [On Deletion] played 1 [Familiar] token");
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
