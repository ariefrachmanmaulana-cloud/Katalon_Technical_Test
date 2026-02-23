package mytools

import org.apache.kafka.clients.consumer.KafkaConsumer
import com.kms.katalon.core.annotation.Keyword

public class KafkaUtility {
    @Keyword
    def verifyKafkaIntegration() {
        println "Kafka Library and Keyword Integrated Successfully"
    }
}