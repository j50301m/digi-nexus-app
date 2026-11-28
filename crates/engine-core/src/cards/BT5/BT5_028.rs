//! BT5-028 CrysPaledramon（クリスペイルドラモン） — Blue Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Dragonkin], Data.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] Trash the bottom digivolution card of all of your opponent's Digimon.
//! Inherited: [Your Turn] If your opponent has a Digimon with no digivolution cards in play, this
//!            Digimon gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "all of your opponent's Digimon" — no choice; map each to a bottom-trash op.
    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: Declared::Fixed(1),
    })
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

fn inherited_sec_attack_condition(pctx: &PersistentCtx) -> bool {
    // "if your opponent has a Digimon with no digivolution cards in play".
    !pctx
        .matching(InstanceFilter::opponent_digimon().max_digivolution_cards(0))
        .is_empty()
}

pub static CARD: CardDef = CardDef {
    number: "BT5-028",
    name: "クリスペイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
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
    traits: &[crate::TypeTrait::DRAGONKIN],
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
            "[When Digivolving] Trash the bottom digivolution card of all of your opponent's Digimon.",
            "【進化時】相手のデジモン全ての進化元を、下から1枚破棄する。",
            "【進化時】從最下面廢除對方全體數碼寶貝的進化元卡1張。",
            "【进化时】丢弃对方所有数码宝贝最下方的1张进化源。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_sec_attack_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-BASE4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static U: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_TOP: CardDef = CardDef {
        number: "T-FTOP",
        name: "Foetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.6 top over CrysPaledramon (so CrysPaledramon is the inherited digivolution card).
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolving_trashes_each_opponents_bottom_under_card() {
        let reg = Registry::new(vec![&CARD, &BASE4, &U, &FOE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE4"]));
        g.players[0].hand = vec!["BT5-028".into()];
        g.players[0].deck = vec!["T-BASE4".into()];
        // Two opponent Digimon, each with 1 under-card; one with none (a no-op for it).
        g.players[1].battle.push(inst(10, &["T-U", "T-FTOP"]));
        g.players[1].battle.push(inst(11, &["T-U", "T-FTOP"]));
        g.players[1].battle.push(inst(12, &["T-FTOP"])); // no under-card → untouched
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        for iid in [10, 11] {
            let foe = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .expect("survives");
            assert_eq!(
                foe.stack(),
                vec!["T-FTOP".to_string()],
                "its bottom under-card trashed"
            );
        }
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-U").count(),
            2,
            "both under-cards trashed (mass, no pick)"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 12)
                .map(|i| i.stack().len()),
            Some(1),
            "the under-card-less Digimon is unaffected"
        );
    }

    #[test]
    fn inherited_security_attack_when_opponent_has_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &U, &FOE_TOP, &TOP6]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT5-028", "T-TOP6"])); // CrysPaledramon under Top6
        g.players[1].battle.push(inst(10, &["T-FTOP"])); // opponent Digimon with NO under-cards
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "opponent has a bare Digimon ⇒ ＜Sec A.+1＞"
        );
    }

    #[test]
    fn no_security_attack_when_all_opponents_have_under_cards() {
        let reg = Registry::new(vec![&CARD, &U, &FOE_TOP, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT5-028", "T-TOP6"]));
        g.players[1].battle.push(inst(10, &["T-U", "T-FTOP"])); // has a digivolution card
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no bare opponent Digimon ⇒ no grant"
        );
    }
}
