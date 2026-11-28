//! ST14-03 Candlemon（キャンドモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Flame], Data.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: [On Play] Trash the top 2 cards of your deck.
//!         [On Deletion] If you have 10 or more cards in your trash, ＜Draw 1＞. (Draw 1 card from
//!         your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! Both boxes use existing ops; the `[On Play]` mill fires the M1 deck-trash triggers. The
//! `[On Deletion]` trash-count check reads the live trash (which already includes this card, since
//! a deleted Digimon's top card is in the trash by §4-7-8 before the trigger resolves).

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 2,
    }]))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    if ctx.game.trash_len(ctx.controller) >= 10 {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST14-03",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trash the top 2 cards of your deck.",
                "【登場時】自分のデッキの上から2枚破棄する。",
                "【登場時】從我方卡組最上面廢除2張卡片。",
                "【登场时】丢弃我方卡组最上方的2张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you have 10 or more cards in your trash, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【消滅時】自分のトラッシュが10枚以上のとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【消滅時】我方廢卡區有10張卡片以上時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【消灭时】当我方的废弃区中有10张或更多卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5000: CardDef = CardDef {
        number: "T-OPP5000",
        name: "Opp5000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_trashes_top_2() {
        let reg = Registry::new(vec![&CARD, &OPP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST14-03".into()];
        g.players[0].deck = vec!["X1".into(), "X2".into(), "X3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].trash.len(), 2);
        assert_eq!(e.committed().players[0].deck.len(), 1);
    }

    // Candlemon (1000 DP) attacks a suspended 5000 → loses the battle → deleted → [On Deletion].
    fn deletion_game(trash_count: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST14-03"]));
        let mut opp = stack_of(20, &["T-OPP5000"]);
        opp.suspended = true; // attackable
        g.players[1].battle.push(opp);
        g.players[0].trash = (0..trash_count)
            .map(|i| format!("J{i}"))
            .map(Into::into)
            .collect();
        g.players[0].deck = vec!["DRAWME".into()];
        g.next_iid = 100;
        g
    }

    #[test]
    fn on_deletion_draws_when_trash_10_or_more() {
        let reg = Registry::new(vec![&CARD, &OPP5000]);
        // 10 in trash before deletion; Candlemon joins (→11) and the check (>=10) passes → draw.
        let g = deletion_game(10);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].battle.iter().all(|i| i.iid != 1)); // Candlemon deleted
        assert!(c.players[0].hand.iter().any(|x| x == "DRAWME")); // drew
        assert!(c.players[0].deck.is_empty());
    }

    #[test]
    fn on_deletion_no_draw_under_10() {
        let reg = Registry::new(vec![&CARD, &OPP5000]);
        // 2 in trash before deletion; +Candlemon = 3 < 10 → no draw.
        let g = deletion_game(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].battle.iter().all(|i| i.iid != 1)); // deleted
        assert_eq!(c.players[0].deck.len(), 1); // no draw
    }
}
