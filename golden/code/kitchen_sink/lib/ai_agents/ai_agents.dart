/// Saved AI agent configuration. Provider deployment is configured separately.
class FFAiAgent {
  const FFAiAgent({
    required this.name,
    required this.provider,
    required this.model,
    required this.systemMessage,
    required this.temperature,
    required this.topP,
    required this.maxTokens,
    required this.responseType,
    required this.inputTypes,
    this.preloadedMessages = const [],
  });

  final String name;
  final String provider;
  final String model;
  final String systemMessage;
  final double temperature;
  final double topP;
  final int maxTokens;
  final String responseType;
  final List<String> inputTypes;
  final List<Map<String, String>> preloadedMessages;
}

const ffAiAgents = <String, FFAiAgent>{
  'Support Bot': FFAiAgent(
    name: 'Support Bot',
    provider: 'OPENAI',
    model: 'gpt-4.1',
    systemMessage: 'You are a helpful assistant.',
    temperature: 1.0,
    topP: 1.0,
    maxTokens: 4096,
    responseType: 'TEXT',
    inputTypes: ['TEXT', 'IMAGE'],
    preloadedMessages: [{'role': 'user', 'content': 'Hi'}, {'role': 'assistant', 'content': 'Hello! How can I help?'}],
  ),
};
