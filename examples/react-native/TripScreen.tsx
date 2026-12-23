import { Ionicons } from '@expo/vector-icons';
import { Pressable, ScrollView, StyleSheet, Text, useColorScheme, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import tokens from '../../skills/apple-design/tokens.json';

const { control, radius, space, text } = tokens;

interface Stop {
  icon: 'home-outline' | 'restaurant-outline' | 'bed-outline';
  title: string;
  detail: string;
  time: string;
}

const STOPS: Stop[] = [
  { icon: 'home-outline', title: 'Fushimi Inari Shrine', detail: 'Walk to the summit, about 2 hours', time: '10:00' },
  { icon: 'restaurant-outline', title: 'Lunch at Nishiki Market', detail: 'No booking needed', time: '13:00' },
  { icon: 'bed-outline', title: 'Check in at the guesthouse', detail: 'Higashiyama, 2 nights', time: '16:00' },
];

interface Props {
  onAdd: () => void;
  onShowTicket: () => void;
  onOpenStop: (stop: Stop) => void;
}

export function TripScreen({ onAdd, onShowTicket, onOpenStop }: Props) {
  const color = tokens.color[useColorScheme() === 'dark' ? 'dark' : 'light'];
  const primary = { color: color.label };
  const secondary = { color: color['label-secondary'] };
  const card = [styles.card, { backgroundColor: color.surface }];

  return (
    <SafeAreaView style={[styles.screen, { backgroundColor: color['background-grouped'] }]}>
      <ScrollView contentContainerStyle={styles.content}>
        <View style={styles.header}>
          <View style={styles.grow}>
            <Text style={[styles.subhead, secondary]}>Friday, April 3</Text>
            <Text accessibilityRole="header" style={[styles.largeTitle, primary]}>Kyoto</Text>
          </View>
          <Pressable
            accessibilityRole="button"
            accessibilityLabel="Add to today's plan"
            onPress={onAdd}
            style={({ pressed }) => [styles.iconButton, { backgroundColor: color.fill }, pressed && styles.pressed]}
          >
            <Ionicons name="add" size={24} color={color.label} />
          </Pressable>
        </View>

        <View style={[card, styles.next]}>
          <Text style={[styles.status, { color: color.success }]}>Leaves in 24 min, on time</Text>
          <Text accessibilityRole="header" style={[styles.title2, primary]}>Nara Line to Inari</Text>
          <Text style={[styles.body, secondary]}>9:42 to 9:47, platform 10</Text>
          <Pressable
            accessibilityRole="button"
            onPress={onShowTicket}
            style={({ pressed }) => [styles.primaryButton, { backgroundColor: color['accent-fill'] }, pressed && styles.pressed]}
          >
            <Text style={[styles.headline, { color: color['on-accent-fill'] }]}>Show ticket</Text>
          </Pressable>
        </View>

        <Text accessibilityRole="header" style={[styles.title3, primary]}>Later today</Text>
        <View style={card}>
          {STOPS.map((stop) => (
            <Pressable
              key={stop.title}
              accessibilityRole="button"
              onPress={() => onOpenStop(stop)}
              style={({ pressed }) => [styles.row, pressed && { backgroundColor: color.fill }]}
            >
              <Ionicons name={stop.icon} size={24} color={color.accent} />
              <View style={styles.grow}>
                <Text style={[styles.body, primary]}>{stop.title}</Text>
                <Text style={[styles.footnote, secondary]}>{stop.detail}</Text>
              </View>
              <Text style={[styles.body, secondary]}>{stop.time}</Text>
            </Pressable>
          ))}
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}

const textStyle = ({ size, line, weight }: { size: number; line: number; weight: number }) =>
  ({ fontSize: size, lineHeight: line, fontWeight: `${weight}` as '400' | '600' });

const styles = StyleSheet.create({
  screen: { flex: 1 },
  content: { padding: space.lg, gap: space.lg },
  header: { flexDirection: 'row', alignItems: 'flex-end' },
  grow: { flex: 1 },
  card: { borderRadius: radius.lg, overflow: 'hidden' },
  next: { padding: space.lg, gap: space.xs },
  row: { flexDirection: 'row', alignItems: 'center', gap: space.md, minHeight: control.default, padding: space.md },
  iconButton: {
    width: control.default,
    height: control.default,
    borderRadius: radius.full,
    alignItems: 'center',
    justifyContent: 'center',
  },
  primaryButton: {
    minHeight: control.default,
    marginTop: space.lg,
    padding: space.md,
    borderRadius: radius.full,
    alignItems: 'center',
  },
  pressed: { opacity: 0.6 },
  largeTitle: { ...textStyle(text['large-title']), fontWeight: '700' },
  title2: { ...textStyle(text.title2), fontWeight: '600' },
  title3: { ...textStyle(text.title3), fontWeight: '600' },
  headline: textStyle(text.headline),
  body: textStyle(text.body),
  subhead: textStyle(text.subhead),
  status: { ...textStyle(text.subhead), fontWeight: '600' },
  footnote: textStyle(text.footnote),
});
