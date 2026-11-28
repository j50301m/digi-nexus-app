//! ST8-04 Veemon（ブイモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mini Dragon].
//! Digivolve: cost 0 from a Lv.2 Blue.
//! Effect: [Your Turn] If your opponent has a level 6 or higher Digimon in play, this Digimon
//!         can digivolve into an [UlforceVeedramon] in your hand for a memory cost of 4,
//!         ignoring its digivolution requirements.
//! Inherited: [When Attacking] If you have 7 or fewer cards in your hand, trigger ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//!

use crate::cards::prelude::*;

/// O1 grant condition: the opponent has at least one Lv.6-or-higher Digimon in play (static
/// `min_level` only, per the `PersistentCtx::matching` contract).
fn opponent_has_lv6_plus(ctx: &PersistentCtx) -> bool {
    !ctx.matching(InstanceFilter::opponent_digimon().min_level(6))
        .is_empty()
}

fn inherited_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(ctx.controller) <= 7 {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST8-04",
    name: "ブイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Free,
    form: Form::Rookie,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MINI_DRAGON],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "アルフォースブイドラモン",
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
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 7 or fewer cards in your hand, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】自分の手札が7枚以下のとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】我方手牌7張以下時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当我方持有的手牌不多于7张时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An "UlforceVeedramon" stub whose printed digivolve line is Lv.5 — so a Lv.3 Veemon can
    // NEVER satisfy it; only the O1 grant enables the digivolution.
    static ULFORCE: CardDef = CardDef {
        number: "T-ULF",
        name: "アルフォースブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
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
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A Lv.5 host so the inherited [When Attacking] is live (Veemon underneath).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_ulforce_digivolve_when_opponent_has_lv6() {
        let reg = Registry::new(vec![&CARD, &ULFORCE, &MEGA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // headroom; assert the cost-4 was paid
        g.players[0].battle.push(stack_of(1, &["ST8-04"])); // Veemon on field (top)
        g.players[0].hand = vec!["T-ULF".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // the §8-1-3 bonus draw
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
        let veemon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(veemon.stack(), vec!["ST8-04", "T-ULF"]); // UlforceVeedramon stacked on
        assert_eq!(c.memory, 1); // grant cost 4 paid (5 → 1)
    }

    #[test]
    fn no_grant_when_opponent_lacks_lv6() {
        let reg = Registry::new(vec![&CARD, &ULFORCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST8-04"]));
        g.players[0].hand = vec!["T-ULF".into()];
        // opponent has no Lv.6+ ⇒ grant inactive; the printed Lv.5 line can't apply to a Lv.3.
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
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST8-04"]); // unchanged
        assert_eq!(c.players[0].hand, vec!["T-ULF".to_string()]);
    }

    fn inherited_attack_draw(hand: usize) -> usize {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST8-04", "T-TOP"])); // Veemon under attacker
        g.players[0].hand = vec![("T-FILL".to_string()).into(); hand];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()]; // resolves the attack cleanly
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        e.committed().players[0].hand.len()
    }

    #[test]
    fn inherited_draws_with_seven_or_fewer_cards() {
        // 7 cards in hand at attack → draw 1 → 8 (one came from deck, hand cards unchanged set).
        assert_eq!(inherited_attack_draw(7), 8);
    }

    #[test]
    fn inherited_no_draw_with_eight_cards() {
        assert_eq!(inherited_attack_draw(8), 8); // condition not met (8 > 7)
    }
}
