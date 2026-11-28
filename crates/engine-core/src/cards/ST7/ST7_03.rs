//! ST7-03 Guilmon（ギルモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile].
//! Digivolve: cost 0 from a Lv.2 Red.
//! Effect: [Your Turn] If your opponent has a level 6 or higher Digimon in play, this
//!         Digimon can digivolve into a [Gallantmon] in your hand for a memory cost of 4,
//!         ignoring its digivolution requirements.
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon is deleted, trigger
//!            ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!

use crate::cards::prelude::*;

/// O1 grant condition: the opponent has at least one Lv.6-or-higher Digimon in play. Uses
/// only the static `min_level` filter (no effective-DP/keyword read), per the
/// `PersistentCtx::matching` contract.
fn opponent_has_lv6_plus(ctx: &PersistentCtx) -> bool {
    !ctx.matching(InstanceFilter::opponent_digimon().min_level(6))
        .is_empty()
}

fn inherited_draw(ctx: &Ctx) -> RunResult {
    if opponent_digimon_deleted_on_your_turn(ctx) {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST7-03",
    name: "ギルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Rookie,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::REPTILE],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "デュークモン",
        into_pred: None,
        cost: 4,
        condition: opponent_has_lv6_plus,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに１回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an opponent's Digimon is deleted, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに１回］相手のデジモンが消滅したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］對方的數碼寶貝消滅時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A "Gallantmon" stub whose printed digivolve line is Lv.5 (cost 3) — so a Lv.3 Guilmon
    // can NEVER satisfy it; only the O1 grant enables the digivolution.
    static GALLANTMON: CardDef = CardDef {
        number: "T-GALL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
        ..CardDef::EMPTY
    };
    static MEGA: CardDef = CardDef {
        number: "T-MEGA",
        name: "Megamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static ROOKIE: CardDef = CardDef {
        number: "T-RK",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    fn kill(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kill(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_gallantmon_digivolve_when_opponent_has_lv6() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON, &MEGA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // headroom so we can assert the cost-4 was paid (and the turn won't flip)
        g.players[0].battle.push(stack_of(1, &["ST7-03"])); // Guilmon on field (top)
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // a card for the §8-1-3 draw
        g.players[1].battle.push(stack_of(10, &["T-MEGA"])); // opponent Lv.6 ⇒ grant active
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let guilmon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(guilmon.stack(), vec!["ST7-03", "T-GALL"]); // Gallantmon stacked on
        assert_eq!(c.players[0].hand, vec!["T-FILL".to_string()]); // drew 1 (Gallantmon gone)
        assert_eq!(c.memory, 1); // the grant's memory cost of 4 was paid (5 → 1)
    }

    #[test]
    fn no_grant_when_opponent_lacks_lv6() {
        // Opponent's biggest is a Lv.3 ⇒ grant inactive; the printed Lv.5 line can't apply to
        // a Lv.3 Guilmon ⇒ the digivolution is illegal (no-op).
        let reg = Registry::new(vec![&CARD, &GALLANTMON, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-03"]));
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[1].battle.push(stack_of(10, &["T-RK"])); // only Lv.3
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST7-03"]); // unchanged
        assert_eq!(c.players[0].hand, vec!["T-GALL".to_string()]); // Gallantmon still in hand
    }

    #[test]
    fn inherited_draws_when_opponent_deleted_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &MEGA, &KILL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-03", "T-CARR"])); // Guilmon under carrier
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-MEGA"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced [Delete] target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // victim deleted
        assert_eq!(e.committed().players[0].hand, vec!["T-FILL".to_string()]); // drew 1
    }
}
