public class Streaming implements Service{
   
   private String title;
   private String category;
   private double costPerDay;
   private int days;
   private String type;

   public Streaming(String title, String category, double costPerDay, int days, String type) {
      this.title = title;
      this.category = category;
      this.costPerDay = costPerDay;
      this.days = days;
      this.type = type;
   }

   // Getters and setters
   public String getTitle() {
      return title;
   }
   public void setTitle(String title) {
      this.title = title;
   }
   public String getCategory() {
      return category;
   }
   public void setCategory(String category) {
      this.category = category;
   }
   public double getCostPerDay() {
      return costPerDay;
   }
   public void setCostPerDay(double costPerDay) {
      this.costPerDay = costPerDay;
   }
   public int getDays() {
      return days;
   }
   public void setDays(int days) {
      this.days = days;
   }
   public String getType() {
      return type;
   }
   public void setType(String type) {
      this.type = type;
   }
   
   @Override
   public String getServiceType(){
      return type;
   }

   @Override
   public double calculateShippingFee(){
      return 0;
   }

   @Override
   public double calculateService(){
      return (days * costPerDay) + calculateShippingFee();
   }

   @Override
   public String displayServiceInfo(){
      return ("Title : " + title + "\n" + 
      "Category: " + category + "\n" +
      "Cost Per Day: $" + costPerDay + "\n" +
      "Rental Days: " + days);
   }
}
